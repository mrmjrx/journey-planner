use std::collections::HashMap;
use serde::{Deserialize, Serialize};
pub use crate::fares::route_finder::{get_cheapest_distances, RouteFinder};
pub use crate::fares::FARE_FILE_VERSION;


#[allow(clippy::struct_field_names)]
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct Route {
    route_code: String,
    description: String,
    included_locations: Vec<String>,
    excluded_locations: Vec<String>,
}

impl Route {
    pub fn parse_from_line(line: &str) -> Self {
        let route_code: String = line[2..7].to_string();
        let description: String = line[31..47].to_string();

        Self {
            route_code,
            description,
            included_locations: Vec::new(),
            excluded_locations: Vec::new(),
        }
    }
}

pub fn parse_routes() -> HashMap<String, Route> {
    use std::fs::read_to_string;

    let file_text: String = read_to_string(format!("data/fares/{FARE_FILE_VERSION}.RTE")).unwrap();

    let mut routes: HashMap<String, Route> = file_text
        .lines()
        .filter(|line: &&str| line.starts_with("RR"))
        .map(Route::parse_from_line)
        .map(|route: Route| (route.route_code.clone(), route))
        .collect();

    for line in file_text
        .lines()
        .filter(|line: &&str| line.starts_with("RL"))
    {
        let route_code: &str = line[2..7].as_ref();
        let nlc_code: String = line[18..22].to_string();

        let is_include: bool = &line[25..25] == "I";
        
        let route: &mut Route = routes.get_mut(route_code).expect("Route detail should pertain to existing route");
        
        if is_include {
            if route.included_locations.contains(&nlc_code) { continue; }
            route.included_locations.push(nlc_code);
        } else {
            if route.excluded_locations.contains(&nlc_code) { continue; }
            route.excluded_locations.push(nlc_code);
        }
    }

    routes
}
