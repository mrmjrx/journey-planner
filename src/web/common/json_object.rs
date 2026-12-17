use crate::fares::FareLocation;
use crate::timetable::{time_from_int, Schedule, StationMap, TrainHop};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct Station {
    pub name: String,
    pub nlc_code: String,
    pub crs_code: String,
    pub descriptor: String,
}

impl Station {
    pub fn from_fare_station(fare_location: &FareLocation) -> Self {
        Self {
            name: fare_location.long_name.clone(),
            nlc_code: fare_location.nlc_code.clone(),
            crs_code: fare_location
                .crs_code
                .clone()
                .unwrap_or(String::from("???")),
            descriptor: fare_location.descriptor.clone(),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct JsonRoute {
    pub origin: Station,
    pub dest: Station,
    pub connections: Vec<Connection>,
    pub cost: u32
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct Connection {
    pub schedule_uid: String,
    pub operator: String,
    pub all_stops: Vec<(String, String)>,
    pub board_at: usize,
    pub leave_at: usize,
}

impl Connection {
    pub fn from_train_hop(
        train_hop: &TrainHop,
        schedule_map: &HashMap<String, Schedule>,
        station_map: &StationMap,
        toc_name_map: &HashMap<String, String>,
    ) -> Self {
        let schedule_uid: &str = train_hop.get_schedule_uid();
        let schedule: &Schedule = schedule_map.get(schedule_uid).unwrap();

        let operator: String = toc_name_map
            .get(schedule.toc_code.as_ref().unwrap())
            .unwrap()
            .clone();

        let all_stops: Vec<(String, String)> = schedule
            .stops
            .iter()
            .enumerate()
            .map(|(i, stop)| {
                (
                    format!(
                        "{} [{}]",
                        station_map.get_crs(stop.stop_crs()).unwrap().station_name,
                        stop.stop_crs()
                    ),
                    time_from_int(if i == train_hop.get_to_index() {
                        stop.arr_time().unwrap()
                    } else {
                        stop.dep_time().or(stop.arr_time()).unwrap()
                    }),
                )
            })
            .collect();

        Connection {
            schedule_uid: schedule_uid.to_string(),
            operator,
            all_stops,
            board_at: train_hop.get_from_index(),
            leave_at: train_hop.get_to_index(),
        }
    }
}

