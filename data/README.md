# Data Directory

This directory is for storing OpenStreetMap (OSM) data files used by TurboEngine.

## Downloading OSM Data

To use real-world routing with TurboEngine, download OSM data for your region:

### Option 1: Geofabrik (Recommended)

Download pre-processed regional extracts from [Geofabrik](https://download.geofabrik.de/):

```bash
# Example: Download Iran OSM data
cd data
wget https://download.geofabrik.de/asia/iran-latest.osm.pbf

# Example: Download a US state
wget https://download.geofabrik.de/north-america/us/california-latest.osm.pbf

# Example: Download a European country
wget https://download.geofabrik.de/europe/germany-latest.osm.pbf
```

### Option 2: BBBike

For city-specific data, use [BBBike](https://extract.bbbike.org/):

1. Select your area of interest on the map
2. Choose "OSM XML/PBF" format
3. Download the generated file

### Option 3: OpenStreetMap.org

For custom areas:

1. Visit [OpenStreetMap Export](https://www.openstreetmap.org/export)
2. Select your region
3. Export as `.osm.pbf`

## Importing OSM Data

Once downloaded, import the data into TurboEngine:

```bash
# Import OSM data
cargo run --release --bin osm-importer -- --input data/your-region.osm.pbf

# Or using the compiled binary
./target/release/osm-importer --input data/your-region.osm.pbf
```

## File Format

Place `.osm.pbf` files in this directory. The `.gitignore` is configured to exclude these large binary files from version control.

## Notes

- **File sizes**: OSM files can be large (100MB - 10GB+)
- **Not included**: OSM files are not included in the repository
- **Regional data**: Download only the regions you need
- **Updates**: OSM data is typically updated daily on Geofabrik
