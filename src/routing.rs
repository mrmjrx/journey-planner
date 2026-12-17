mod point;
mod station;
mod group;
mod routes;

use std::collections::HashMap;
use std::fs::read_to_string;
use point::RoutingPoint;

pub const ROUTING_FILE_VERSION: &str = "RJRG0970";

type StationCRS = String;
type RoutingGroupCode = String;
type MapCode = String;
type MileHundredths = i32;

pub fn get_station_distances() -> HashMap<StationCRS, Vec<(StationCRS, MileHundredths)>> {
    let file_text: String =
        read_to_string(format!("data/routeing/{ROUTING_FILE_VERSION}.RGD")).unwrap();

    let mut station_distances_map: HashMap<StationCRS, Vec<(StationCRS, MileHundredths)>> =
        HashMap::new();

    for line in file_text.lines() {
        let from: &str = &line[0..3];

        if !station_distances_map.contains_key(from) {
            station_distances_map.insert(from.to_string(), Vec::new());
        }

        let to: String = line[4..7].to_string();
        let distance: i32 = line[8..line.len()].replace('.', "").parse().unwrap();

        station_distances_map
            .get_mut(from)
            .unwrap()
            .push((to, distance));
    }

    station_distances_map
}

pub fn get_intermap_links() -> HashMap<StationCRS, Vec<(RoutingPoint, MapCode)>> {
    let file_text: String =
        read_to_string(format!("data/routeing/{ROUTING_FILE_VERSION}.RGL")).unwrap();
    let mut map_links: HashMap<StationCRS, Vec<(RoutingPoint, MapCode)>> = HashMap::new();

    for line in file_text.lines().filter(|l| !l.starts_with('/')) {
        let origin_point: &str = &line[0..3];

        if RoutingPoint::is_routing_group_code(line) {
            continue;
        }

        if !map_links.contains_key(origin_point) {
            map_links.insert(origin_point.to_string(), Vec::new());
        }

        let toPoint: RoutingPoint = RoutingPoint::from_code(&line[4..7]);
        let mapCode: MapCode = line[8..10].to_string();

        map_links
            .get_mut(origin_point)
            .unwrap()
            .push((toPoint, mapCode));
    }

    map_links
}


pub fn get_map_names() -> HashMap<MapCode, String> {
    let file_text: String = read_to_string(format!("data/routeing/{ROUTING_FILE_VERSION}.RGM")).unwrap();

    let mut map_names: HashMap<MapCode, String> = HashMap::new();
    let mut map_desc: String = String::new();

    for line in file_text.lines().filter(|l| !l.starts_with("/!!")) {
        if line.starts_with("/ ") {
            map_desc = line.trim_start_matches("/ ").to_string();
            continue;
        }

        map_names.insert(line.trim().to_string(), map_desc);
        map_desc = String::new();
    }

    map_names
}