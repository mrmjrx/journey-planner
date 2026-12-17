#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct ScheduleStop {
    stop_crs: String,
    platform: String,
    dep_time: Option<u16>, // represents minutes since 00:00
    arr_time: Option<u16>,
}

impl ScheduleStop {
    pub fn dep_time(&self) -> Option<u16> {
        self.dep_time
    }

    pub fn arr_time(&self) -> Option<u16> {
        self.arr_time
    }

    pub fn platform(&self) -> &str {
        &self.platform
    }

    pub fn stop_crs(&self) -> &str {
        &self.stop_crs
    }

    pub fn new(
        stop_crs: String,
        platform: String,
        dep_time: Option<u16>,
        arr_time: Option<u16>,
    ) -> Self {
        Self {
            stop_crs,
            platform,
            dep_time,
            arr_time,
        }
    }
}
