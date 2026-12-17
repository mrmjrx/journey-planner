use crate::routing::point::RoutingPoint;
use crate::routing::{MapCode, ROUTING_FILE_VERSION};
use std::collections::{HashMap, VecDeque};
use std::fs::read_to_string;

type MapRoute = Vec<MapCode>;

pub fn get_permitted_routes() -> HashMap<(RoutingPoint, RoutingPoint), Vec<MapRoute>> {
    read_to_string(format!("data/routeing/{ROUTING_FILE_VERSION}.RGR"))
        .unwrap()
        .lines()
        .filter(|line: &&str| !line.starts_with('/'))
        .map(|line: &str| {
            let mut line_parts: VecDeque<String> = line.split(',').map(String::from).collect();
            (
                (
                    line_parts
                        .pop_front()
                        .expect("The length of a processed line should be at least 3"),
                    line_parts
                        .pop_front()
                        .expect("The length of a processed line should be at least 3"),
                ),
                line_parts.into_iter().collect::<Vec<_>>(),
            )
        })
        .fold(HashMap::new(), |mut acc, ((from, to), route)| {
            acc.entry((RoutingPoint::from_code(&from), RoutingPoint::from_code(&to))).or_insert_with(Vec::new).push(route); acc
        })
}
