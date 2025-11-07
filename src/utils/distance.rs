use crate::models::input::Coordinates;

const EARTH_RADIUS_KM: f64 = 6371.0;

pub fn haversine_distance(from: Coordinates, to: Coordinates) -> u64 {
    let lat1 = from.lat().to_radians();
    let lat2 = to.lat().to_radians();
    let delta_lat = (to.lat() - from.lat()).to_radians();
    let delta_lon = (to.lon() - from.lon()).to_radians();

    let a = (delta_lat / 2.0).sin().powi(2)
        + lat1.cos() * lat2.cos() * (delta_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    (EARTH_RADIUS_KM * c * 1000.0) as u64
}

pub fn manhattan_distance(from: Coordinates, to: Coordinates) -> u64 {
    let lat_diff = (to.lat() - from.lat()).abs();
    let lon_diff = (to.lon() - from.lon()).abs();
    
    let lat_dist = lat_diff * 111_000.0;
    let lon_dist = lon_diff * 111_000.0 * from.lat().to_radians().cos();
    
    (lat_dist + lon_dist) as u64
}

pub fn estimate_duration(distance_meters: u64, avg_speed_kmh: f64) -> u64 {
    let distance_km = distance_meters as f64 / 1000.0;
    let hours = distance_km / avg_speed_kmh;
    (hours * 3600.0) as u64
}

