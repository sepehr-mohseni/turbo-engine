use crate::routing::osm::parser::OsmData;
use bincode::{deserialize_from, serialize_into};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

pub fn cache_osm_data<P: AsRef<Path>>(data: &OsmData, cache_path: P) -> std::io::Result<()> {
    let file = File::create(cache_path)?;
    let writer = BufWriter::new(file);
    serialize_into(writer, data).map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::Other, format!("Serialization failed: {}", e))
    })
}

pub fn load_cached_osm_data<P: AsRef<Path>>(cache_path: P) -> std::io::Result<OsmData> {
    let file = File::open(cache_path)?;
    let reader = BufReader::new(file);
    deserialize_from(reader).map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::Other, format!("Deserialization failed: {}", e))
    })
}
