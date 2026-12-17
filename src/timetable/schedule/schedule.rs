use crate::timetable::schedule::stop::ScheduleStop;
use std::hash::{DefaultHasher, Hasher};

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Schedule {
    pub uid: String,
    pub days_ran: String,
    pub stops: Vec<ScheduleStop>,
    pub toc_code: Option<String>,
}

impl Schedule {
    pub fn new_schedule(route_uid: String, days_ran: String) -> Self {
        Self {
            uid: route_uid,
            days_ran,
            stops: Vec::new(),
            toc_code: None,
        }
    }

    pub fn get_stop_pattern_hash(&self) -> u64 {
        let mut hasher: DefaultHasher = DefaultHasher::new();

        for stop in &self.stops {
            hasher.write(stop.stop_crs().as_bytes());
        }

        hasher.finish()
    }
}
