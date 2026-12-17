use crate::priority_queue::{PriorityNode, PriorityQueue};
use crate::timetable::route::route::{TrainRoute, train_route_from_crs_arrival_map};
use crate::timetable::schedule::Schedule;
use crate::timetable::{StationMap, TimetableStation};
use std::collections::HashMap;
use log::debug;

const END_OF_DAY: u16 = (24 * 60) - 1; // represents 23:59

#[derive(Debug, Eq, PartialEq, Clone)]
pub(super) struct TimetableRouteNode {
    pub(super) dest_crs: String,
    pub(super) arr_time: u16,
    pub(super) route_uid: String,
    pub(super) route_from_index: usize,
}

impl PriorityNode for TimetableRouteNode {
    fn get_key(&self) -> &str {
        &self.dest_crs
    }

    fn get_path_cost(&self) -> u32 {
        u32::from(self.arr_time)
    }
}

pub fn get_fastest_route(
    station_map: &StationMap,
    schedule_map: &HashMap<String, Schedule>,
    crs_from: &str,
    crs_to: &str,
    day: u8,
    dep_time: u16,
) -> TrainRoute {
    let mut priority_queue: PriorityQueue<TimetableRouteNode> = PriorityQueue::new();
    let mut crs_arrival_map: HashMap<String, TimetableRouteNode> = HashMap::new();
    let origin_station: &TimetableStation = station_map.get_crs(crs_from).unwrap();

    enqueue_trains_from_station(
        &mut priority_queue,
        schedule_map,
        origin_station,
        day,
        dep_time,
    );

    while !crs_arrival_map.contains_key(crs_to) {
        let Some(route_node) = priority_queue.dequeue() else {
            debug!("priority_queue l={}; crs_arrival_map l={}", priority_queue.len(), crs_arrival_map.len());
            return Vec::new();
        };

        let station: &TimetableStation = station_map
            .get_crs(crs_to)
            .expect("Timetable should refer to valid timetable stations");

        enqueue_trains_from_station(
            &mut priority_queue,
            schedule_map,
            station,
            day,
            route_node.arr_time + u16::from(station.min_change_time),
        );

        crs_arrival_map.insert(route_node.dest_crs.clone(), route_node);
    }

    train_route_from_crs_arrival_map(schedule_map, &crs_arrival_map, crs_from, crs_to)
}

fn enqueue_trains_from_station(
    priority_queue: &mut PriorityQueue<TimetableRouteNode>,
    schedule_map: &HashMap<String, Schedule>,
    station: &TimetableStation,
    day: u8,
    from_dep_time: u16,
) {
    for time in from_dep_time..=END_OF_DAY {
        if !station.scheduled_trains.contains_key(&time) {
            continue;
        }

        let scheduled_trains = station
            .scheduled_trains
            .get(&time)
            .expect("Already ensured scheduled_trains[time] is Some");

        for (days_ran, schedule_uid, stop_index, is_arrival) in scheduled_trains {
            if days_ran.chars().nth(day as usize + 1) == Some('0') {
                continue;
            }

            let schedule: &Schedule = schedule_map
                .get(schedule_uid)
                .expect("scheduled_trains should only contain valid schedule UIDs");

            for stop in schedule.stops.iter().skip(stop_index + 1) {
                priority_queue.enqueue_or_decrease_value(TimetableRouteNode {
                    dest_crs: stop.stop_crs().to_string(),
                    arr_time: stop.arr_time().or(stop.dep_time()).unwrap(),
                    route_uid: schedule_uid.clone(),
                    route_from_index: *stop_index,
                });
            }
        }
    }
}


fn display_arrival_map(arrival_map: &HashMap<String, TimetableRouteNode>, station_map: &StationMap) {
    for (stop, route) in arrival_map {
        println!("{}: {}:{}", station_map.get_crs(stop).unwrap().station_name, route.arr_time / 60, route.arr_time % 60);
    }
}

