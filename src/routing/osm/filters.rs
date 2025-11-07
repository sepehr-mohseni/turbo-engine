pub fn is_routable_highway(highway_type: &str) -> bool {
    matches!(
        highway_type,
        "motorway" | "motorway_link" | "trunk" | "trunk_link" |
        "primary" | "primary_link" | "secondary" | "secondary_link" |
        "tertiary" | "tertiary_link" | "unclassified" | "residential" |
        "living_street" | "service"
    )
}

pub fn should_skip_way(tags: &std::collections::HashMap<String, String>) -> bool {
    if let Some(access) = tags.get("access") {
        if access == "no" || access == "private" {
            return true;
        }
    }
    if let Some(area) = tags.get("area") {
        if area == "yes" {
            return true;
        }
    }
    false
}
