use crate::timetable::route::route_finder::TimetableRouteNode;
use crate::timetable::schedule::{Schedule, ScheduleStop};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::log::{debug, trace};

pub type TrainRoute = Vec<TrainHop>;

#[derive(Debug, Eq, PartialEq, Clone, Hash, Serialize, Deserialize)]
pub struct TrainHop {
    from_crs: String,
    from_dep_time: u16,
    from_stop_index: usize,

    to_crs: String,
    to_arr_time: u16,
    to_stop_index: usize,

    schedule_uid: String,
}

impl TrainHop {
    pub fn get_from_index(&self) -> usize {
        self.from_stop_index
    }

    pub fn get_to_index(&self) -> usize {
        self.to_stop_index
    }

    pub fn get_schedule_uid(&self) -> &str {
        &self.schedule_uid
    }

    pub fn get_arr_time(&self) -> u16 {
        self.to_arr_time
    }
}

pub fn train_route_from_crs_arrival_map(
    schedule_map: &HashMap<String, Schedule>,
    crs_arrival_map: &HashMap<String, TimetableRouteNode>,
    origin: &str,
    dest: &str,
) -> TrainRoute {
    debug!("{crs_arrival_map:#?}");

    let mut route: TrainRoute = Vec::new();

    let mut curr_dest: String = dest.to_string();

    while curr_dest != origin {
        trace!("curr_dest = {}", curr_dest);

        let TimetableRouteNode {
            arr_time,
            route_uid,
            route_from_index,
            ..
        } = crs_arrival_map
            .get(&curr_dest)
            .expect("curr_dest should be in crs_arrival_map");
        
        let schedule: &Schedule = schedule_map.get(route_uid).unwrap();
        let from_stop: &ScheduleStop = &schedule.stops[*route_from_index];

        let from_crs: String = from_stop.stop_crs().to_string();
        let from_dep_time: u16 = from_stop.dep_time().unwrap();

        let (to_stop_index, _) = &schedule
            .stops
            .iter()
            .enumerate()
            .find(|(i, stop)| i > route_from_index && stop.stop_crs() == curr_dest)
            .unwrap();

        let hop: TrainHop = TrainHop {
            from_crs: from_crs.clone(),
            from_dep_time,
            from_stop_index: *route_from_index,
            to_crs: curr_dest,
            to_arr_time: *arr_time,
            to_stop_index: *to_stop_index,
            schedule_uid: route_uid.clone(),
        };

        route.insert(0, hop);

        curr_dest = from_crs;
    }

    route
}
