use crate::routing::ROUTING_FILE_VERSION;
use std::collections::HashMap;
use std::fs::read_to_string;
use crate::routing::{MapCode, MileHundredths, RoutingGroupCode, StationCRS};
use crate::routing::point::RoutingPoint;

struct RoutingStation {
    station_code: StationCRS,
    routing_group: Option<RoutingGroupCode>,
    routing_points: Vec<RoutingPoint>,
    distances: HashMap<StationCRS, MileHundredths>,
    links: Vec<(RoutingPoint, MapCode)>
}

impl RoutingStation {
    pub fn parse_routing_stations(
        mut physical_link_distances: HashMap<StationCRS, Vec<(StationCRS, i32)>>,
        mut intermap_links: HashMap<StationCRS, Vec<(RoutingPoint, MapCode)>>,
    ) -> (
        HashMap<StationCRS, RoutingStation>,
        HashMap<RoutingGroupCode, Vec<StationCRS>>,
    ) {
        let file_text: String =
            read_to_string(format!("data/routeing/{ROUTING_FILE_VERSION}.RGS")).unwrap();
        let mut station_map: HashMap<StationCRS, RoutingStation> = HashMap::new();
        let mut routing_groups: HashMap<RoutingGroupCode, Vec<StationCRS>> = HashMap::new();

        for line in file_text.lines().filter(|l| !l.starts_with('/')) {
            let components: Vec<&str> = line.split(',').collect();

            let crs: String = components.first().unwrap().to_string();
            let group: String = components.get(5).unwrap().to_string();
            let group: Option<String> = if group.is_empty() { None } else { Some(group) };

            if let Some(group_code) = group.as_ref() {
                if !routing_groups.contains_key(group_code) {
                    routing_groups.insert(group_code.clone(), Vec::new());
                }

                routing_groups
                    .get_mut(group_code)
                    .unwrap()
                    .push(crs.clone());
            }

            let mut routing_points: Vec<RoutingPoint> = Vec::new();
            for i in 1..=4 {
                if !components.get(i).unwrap().is_empty() {
                    routing_points.push(RoutingPoint::from_code(components.get(i).unwrap()));
                }
            }

            station_map.insert(
                crs.clone(),
                RoutingStation {
                    distances: physical_link_distances
                        .remove(&crs)
                        .unwrap()
                        .iter()
                        .cloned()
                        .collect(),
                    links: intermap_links.remove(&crs).unwrap(),
                    station_code: crs,
                    routing_group: group,
                    routing_points,
                },
            );
        }

        (station_map, routing_groups)
    }
}