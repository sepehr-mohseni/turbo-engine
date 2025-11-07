use clap::Parser;
use diesel::prelude::*;
use dotenvy::dotenv;
use osmpbf::{Element, ElementReader};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use turbo_engine::db::{establish_connection_pool, models::*, schema::*};

#[derive(Parser)]
#[command(name = "osm-importer")]
#[command(about = "Import OSM data to PostgreSQL for ML analytics")]
struct Cli {
    #[arg(short, long)]
    input: PathBuf,
    
    #[arg(short, long, default_value = "false")]
    skip_edges: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    env_logger::init();
    
    let cli = Cli::parse();
    
    println!("📊 Importing OSM data to PostgreSQL for ML feature extraction");
    println!("   Source: {}", cli.input.display());
    println!("   Routing queries will still use CH hierarchy (faster)");
    println!();
    
    import_osm_data(&cli.input, cli.skip_edges)?;
    
    println!();
    println!("✅ OSM import complete - ready for ML feature extraction");
    
    Ok(())
}

fn import_osm_data(path: &Path, skip_edges: bool) -> Result<(), Box<dyn std::error::Error>> {
    let pool = establish_connection_pool();
    let mut conn = pool.get()?;
    
    println!("🔍 Pass 1: Collecting way node references...");
    let reader = ElementReader::from_path(path)?;
    let mut way_node_refs = std::collections::HashSet::new();
    let mut ways = Vec::new();
    
    reader.for_each(|element| {
        if let Element::Way(way) = element {
            if is_routable_highway(&way) {
                let way_id = way.id();
                let tags: Vec<(String, String)> = way.tags()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect();
                let refs: Vec<i64> = way.refs().collect();
                
                for &node_id in &refs {
                    way_node_refs.insert(node_id);
                }
                
                ways.push((way_id, tags, refs));
            }
        }
    })?;
    
    println!("📊 Found {} routable ways referencing {} nodes", ways.len(), way_node_refs.len());
    println!("🔍 Pass 2: Extracting node locations...");
    
    let reader = ElementReader::from_path(path)?;
    let mut nodes = HashMap::new();
    
    reader.for_each(|element| {
        if let Element::Node(node) = element {
            if way_node_refs.contains(&node.id()) {
                nodes.insert(node.id(), (node.lat(), node.lon()));
            }
        }
    })?;
    
    println!("📦 Parsed {} nodes, {} ways", nodes.len(), ways.len());
    println!("💾 Inserting nodes into database...");
    
    let node_chunks: Vec<_> = nodes.iter().collect();
    for chunk in node_chunks.chunks(1000) {
        let values: Vec<_> = chunk.iter().map(|(id, _)| {
            NewOsmNode {
                osm_id: **id,
                tags: None,
            }
        }).collect();
        
        diesel::insert_into(osm_nodes::table)
            .values(&values)
            .on_conflict_do_nothing()
            .execute(&mut conn)?;
    }
    
    println!("✅ Imported {} nodes", nodes.len());
    
    if !skip_edges {
        println!("💾 Inserting edges into database...");
        let mut edge_count = 0;
        
        for (way_id, tags, node_refs) in ways {
            let tags_json = if !tags.is_empty() {
                serde_json::to_value(
                    tags.iter().map(|(k, v)| (k.clone(), v.clone())).collect::<HashMap<_, _>>()
                ).ok()
            } else {
                None
            };
            
            for window in node_refs.windows(2) {
                if let [from_id, to_id] = window {
                if let (Some(&(from_lat, from_lon)), Some(&(to_lat, to_lon))) = 
                    (nodes.get(from_id), nodes.get(to_id)) {
                    
                    let distance = ((to_lat - from_lat).powi(2) + (to_lon - from_lon).powi(2)).sqrt() * 111_000.0;
                    let duration = (distance / 50.0) as i32;
                    
                    let edge = NewOsmEdge {
                        osm_way_id: way_id,
                        from_node_id: Some(*from_id),
                        to_node_id: Some(*to_id),
                        distance_meters: distance as f32,
                        duration_seconds: duration,
                        road_type: None,
                        max_speed_kmh: Some(50),
                        oneway: None,
                        tags: tags_json.clone(),
                    };                        diesel::insert_into(osm_edges::table)
                            .values(&edge)
                            .on_conflict_do_nothing()
                            .execute(&mut conn)?;
                        
                        edge_count += 1;
                    }
                }
            }
        }
        
        println!("✅ Imported {} edges", edge_count);
    }
    
    Ok(())
}

fn is_routable_highway(way: &osmpbf::Way) -> bool {
    way.tags().any(|(k, v)| {
        k == "highway" && matches!(v, 
            "motorway" | "trunk" | "primary" | "secondary" | 
            "tertiary" | "residential" | "service" | "motorway_link" |
            "trunk_link" | "primary_link" | "secondary_link"
        )
    })
}
