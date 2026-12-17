use std::collections::HashMap;
use tracing::{event, span::Entered, Level, Span};
use crate::fares::{build_fare_graph, make_flow_map, parse_fare_locations, parse_routes, FareGraph, FareLocation, Flow, Route};
use crate::fares::station_cluster::parse_clusters;
use crate::timetable::{make_schedule_map, StationMap, Schedule, make_toc_name_map};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AppState {
    fare_groups: HashMap<String, Vec<String>>,
    clusters: HashMap<String, Vec<String>>,
    routes: HashMap<String, Route>,
    fare_graph: FareGraph,
    station_map: StationMap,
    schedule_map: HashMap<String, Schedule>,
    toc_name_map: HashMap<String, String>
}

impl AppState {
    pub fn new() -> Self {
        let setup_span: Span = tracing::span!(Level::INFO, "NRE Ingest");
        let _guard: Entered = setup_span.enter();
        
        let fare_locations: Vec<FareLocation> = parse_fare_locations();
        // println!("{}", fare_locations.iter().map(|loc| loc.nlc_code.as_str()).collect::<Vec<_>>().join("\n"));
        event!(Level::INFO, "Extracted fare locations...");
        
        let fare_groups: HashMap<String, Vec<String>> = FareLocation::fare_group_map(&fare_locations);
        // println!("{fare_groups:#?}");
        event!(Level::INFO, "Extracted fare groups...");
        
        let clusters: HashMap<String, Vec<String>> = parse_clusters();
        event!(Level::INFO, "Extracted clusters...");
        
        let routes: HashMap<String, Route> = parse_routes();
        event!(Level::INFO, "Extracted routes...");
        
        let flow_map: HashMap<String, Flow> = make_flow_map();
        event!(Level::INFO, "Extracted flows...");

        let fare_graph: FareGraph = build_fare_graph(fare_locations, &flow_map, fare_groups.clone(), clusters.clone());
        event!(Level::INFO, "Built fare graph...");
        
        let mut station_map: StationMap = StationMap::parse_file();
        event!(Level::INFO, "Built station map...");
        
        let schedule_map: HashMap<String, Schedule> = make_schedule_map(&station_map);
        event!(Level::INFO, "Built schedule map...");
        
        station_map.apply_schedule_map(&schedule_map);
        event!(Level::INFO, "Applied schedules...");

        let toc_name_map: HashMap<String, String> = make_toc_name_map();
        
        Self {
            fare_groups,
            clusters,
            routes,
            fare_graph,
            station_map,
            schedule_map,
            toc_name_map
        }
    }
    
    pub fn get_fare_graph(&self) -> &FareGraph {
        &self.fare_graph
    }
    
    pub fn get_fare_groups(&self) -> &HashMap<String, Vec<String>> {
        &self.fare_groups
    }
    
    pub fn get_station_clusters(&self) -> &HashMap<String, Vec<String>> {
        &self.clusters
    }
    
    pub fn get_routes(&self) -> &HashMap<String, Route> {
        &self.routes
    }
    
    pub fn get_schedule_map(&self) -> &HashMap<String, Schedule> {
        &self.schedule_map
    }
    
    pub fn get_timetable_station_map(&self) -> &StationMap {
        &self.station_map
    }

    pub fn get_toc_name_map(&self) -> &HashMap<String, String> {
        &self.toc_name_map
    }
}
