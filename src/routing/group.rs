use crate::routing::ROUTING_FILE_VERSION;
use std::collections::HashMap;
use std::fs::read_to_string;
use crate::routing::{RoutingGroupCode, StationCRS};

struct RoutingGroup {
    group_code: RoutingGroupCode,
    description: String,
    contained_stations: Vec<StationCRS>,
    main_station: StationCRS,
}

impl RoutingGroup {
    pub fn parse_routing_groups(
        mut members: HashMap<RoutingGroupCode, Vec<StationCRS>>,
    ) -> HashMap<RoutingGroupCode, RoutingGroup> {
        let file_text: String =
            read_to_string(format!("data/routeing/{ROUTING_FILE_VERSION}.RGG")).unwrap();

        let mut group_map: HashMap<RoutingGroupCode, RoutingGroup> = HashMap::new();

        let mut prev_line: &str = "";

        for line in file_text.lines() {
            if line.starts_with('/') {
                prev_line = line.trim_start_matches("/ ");
                continue;
            }

            let code: String = line[0..3].to_string();
            let main_station: StationCRS = line[4..7].to_string();

            group_map.insert(
                code.clone(),
                RoutingGroup {
                    contained_stations: members.remove(&code).unwrap(),
                    description: prev_line.to_string(),
                    group_code: code,
                    main_station,
                },
            );
        }

        group_map
    }
}