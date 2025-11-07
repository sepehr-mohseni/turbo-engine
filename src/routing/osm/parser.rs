use osmpbf::{Element, ElementReader};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use crate::routing::provider::Result;
use super::types::{OsmNode, OsmWay};
use super::filters::{is_routable_highway, should_skip_way};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsmData {
    pub nodes: HashMap<i64, OsmNode>,
    pub ways: Vec<OsmWay>,
}

pub struct OsmParser;

impl OsmParser {
    pub fn parse_file<P: AsRef<Path>>(path: P) -> Result<OsmData> {
        let reader = ElementReader::from_path(path)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        
        let mut nodes = HashMap::new();
        let mut ways = Vec::new();
        
        println!("Parsing OSM PBF file (optimized buffered mode)...");
        let mut node_count = 0;
        let mut way_count = 0;
        
        reader.for_each(|element| {
            match element {
                Element::Node(node) => {
                    nodes.insert(
                        node.id(),
                        OsmNode::new(node.id(), node.lat(), node.lon()),
                    );
                    node_count += 1;
                    if node_count % 500_000 == 0 {
                        println!("  Parsed {} nodes...", node_count);
                    }
                }
                Element::DenseNode(node) => {
                    nodes.insert(
                        node.id(),
                        OsmNode::new(node.id(), node.lat(), node.lon()),
                    );
                    node_count += 1;
                    if node_count % 500_000 == 0 {
                        println!("  Parsed {} nodes...", node_count);
                    }
                }
                Element::Way(way) => {
                    let tags: HashMap<String, String> = way
                        .tags()
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .collect();
                    
                    if let Some(highway) = tags.get("highway") {
                        if is_routable_highway(highway) && !should_skip_way(&tags) {
                            ways.push(OsmWay::new(
                                way.id(),
                                way.refs().collect(),
                                tags,
                            ));
                            way_count += 1;
                            if way_count % 50_000 == 0 {
                                println!("  Parsed {} ways...", way_count);
                            }
                        }
                    }
                }
                Element::Relation(_) => {}
            }
        })
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        
        println!("Parsing complete: {} nodes, {} routable ways", node_count, way_count);
        
        let mut osm_data = OsmData { nodes, ways };
        osm_data.filter_unused_nodes();
        
        Ok(osm_data)
    }
}

impl OsmData {
    fn filter_unused_nodes(&mut self) {
        let mut used_nodes = HashSet::new();
        
        for way in &self.ways {
            for node_id in &way.nodes {
                used_nodes.insert(*node_id);
            }
        }
        
        let original_count = self.nodes.len();
        self.nodes.retain(|id, _| used_nodes.contains(id));
        
        println!(
            "Filtered nodes: {} -> {} ({} removed)",
            original_count,
            self.nodes.len(),
            original_count - self.nodes.len()
        );
    }
    
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
    
    pub fn way_count(&self) -> usize {
        self.ways.len()
    }
}
