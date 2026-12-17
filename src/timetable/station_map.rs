use crate::timetable::schedule::Schedule;
use crate::timetable::TimetableStation;
use crate::timetable::TIMETABLE_FILE_VERSION;
use std::collections::HashMap;
use std::fs::read_to_string;
use tracing::log::{error, trace, warn};

#[derive(Debug, Default, Clone, Eq, PartialEq)]
pub struct StationMap {
    /// `HashMap` where key is TIPLOC and value is CRS code
    tiploc: HashMap<String, String>,

    /// `HashMap` where key is CRS code and value is the station
    crs: HashMap<String, TimetableStation>,

    /// `HashMap` where key is name and value is TIPLOC
    name: HashMap<String, String>,

    schedule_map_applied: bool,
}

impl StationMap {
    pub fn new() -> Self {
        Self {
            tiploc: HashMap::new(),
            crs: HashMap::new(),
            name: HashMap::new(),
            schedule_map_applied: false,
        }
    }

    fn insert(&mut self, station: TimetableStation) {
        let crs_code: String = station.crs_code.clone();

        self.name
            .insert(station.station_name.clone(), crs_code.clone());
        self.tiploc
            .insert(station.tiploc_code.clone(), crs_code.clone());
        self.crs.insert(crs_code, station);
    }

    pub fn contains_name(&self, name: &str) -> bool {
        self.name.contains_key(name)
    }

    pub fn contains_tiploc(&self, tiploc: &str) -> bool {
        self.tiploc.contains_key(tiploc)
    }

    pub fn contains_crs(&self, crs: &str) -> bool {
        self.crs.contains_key(crs)
    }

    pub fn get_mut_name(&mut self, name: &str) -> Option<&mut TimetableStation> {
        let crs_code: String = self.name.get(name)?.clone();

        self.get_mut_crs(&crs_code)
    }

    pub fn get_mut_tiploc(&mut self, tiploc: &str) -> Option<&mut TimetableStation> {
        let crs: String = self.tiploc.get(tiploc)?.clone();

        self.get_mut_crs(&crs)
    }

    pub fn get_mut_crs(&mut self, crs: &str) -> Option<&mut TimetableStation> {
        self.crs.get_mut(crs)
    }

    pub fn get_name(&self, name: &str) -> Option<&TimetableStation> {
        let crs: &str = self.name.get(name)?;

        self.get_crs(crs)
    }

    pub fn get_tiploc(&self, tiploc: &str) -> Option<&TimetableStation> {
        let crs: &str = self.tiploc.get(tiploc)?;

        self.get_crs(crs)
    }

    pub fn get_crs(&self, crs: &str) -> Option<&TimetableStation> {
        self.crs.get(crs)
    }

    pub fn get_crs_of_tiploc(&self, tiploc: &str) -> Option<&String> {
        self.tiploc.get(tiploc)
    }

    pub fn get_crs_of_name(&self, name: &str) -> Option<&String> {
        self.name.get(name)
    }

    pub fn parse_file() -> Self {
        let timetable =
            read_to_string(format!("data/timetable/{TIMETABLE_FILE_VERSION}.MSN")).unwrap();

        Self::parse_lines(timetable.lines())
    }

    pub(super) fn parse_lines<'a>(lines: impl IntoIterator<Item = &'a str>) -> Self {
        let mut station_map: Self = Self::new();
        let mut file_header_handled: bool = false;

        for line in lines
            .into_iter()
            .filter(|line: &&str| line.starts_with('A') || line.starts_with('L'))
        {
            if !file_header_handled {
                file_header_handled = true;
                continue;
            }

            if line.starts_with('A') {
                let station: TimetableStation = TimetableStation::parse_from_line(line);
                if station_map.contains_name(&station.station_name) {
                    trace!("Duplicate station - {}", station.station_name);
                }
                station_map.insert(station);
                continue;
            }

            let original_name: &str = line[5..31].trim();
            let alias: String = line[36..62].trim().to_string();

            if !station_map.contains_name(original_name) {
                trace!(
                    "Attempting to apply alias '{}' to non-existent station '{}'",
                    alias,
                    original_name
                );
                continue;
            }

            station_map
                .get_mut_name(original_name)
                .expect("Alias must only exist for existing stations")
                .alias
                .replace(alias);
        }

        station_map
    }

    pub fn apply_schedule_map(&mut self, schedule_map: &HashMap<String, Schedule>) {
        if self.schedule_map_applied {
            error!("Schedule map applied twice to StationMap");
            return;
        }

        self.schedule_map_applied = true;

        for schedule in schedule_map.values() {
            self.apply_schedule(schedule);
        }
    }

    fn apply_schedule(&mut self, schedule: &Schedule) {
        for (i, stop) in schedule.stops.iter().enumerate() {
            if !self.contains_crs(stop.stop_crs()) {
                if stop.arr_time().is_some() || stop.dep_time().is_some() {
                    warn!("Non timing-stop at {} ({})", stop.stop_crs(), schedule.uid);
                }

                continue;
            }

            let station: &mut TimetableStation = self
                .get_mut_crs(stop.stop_crs())
                .expect("Already ensured CRS contained");

            if let Some(arr_time) = stop.arr_time() {
                station.apply_schedule_stop(arr_time, schedule, i, true);
            }

            if let Some(dep_time) = stop.dep_time() {
                station.apply_schedule_stop(dep_time, schedule, i, false);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StationMap;
    use std::ops::Range;

    fn record(length: usize, fields: &[(Range<usize>, &str)]) -> String {
        let mut line = vec![b' '; length];

        for (range, value) in fields {
            assert!(range.start + value.len() <= range.end);
            line[range.start..range.start + value.len()].copy_from_slice(value.as_bytes());
        }

        String::from_utf8(line).unwrap()
    }

    fn station_line(name: &str, tiploc: &str, crs: &str) -> String {
        record(
            65,
            &[
                (0..1, "A"),
                (5..31, name),
                (36..43, tiploc),
                (49..52, crs),
                (63..65, " 5"),
            ],
        )
    }

    #[test]
    fn parses_stations_indexes_them_and_applies_aliases() {
        let header = "A timetable header".to_string();
        let station = station_line("Test Central", "TSTLOC", "TST");
        let alias = record(
            62,
            &[(0..1, "L"), (5..31, "Test Central"), (36..62, "Test C")],
        );
        let missing_alias = record(
            62,
            &[(0..1, "L"), (5..31, "Unknown Station"), (36..62, "Ignored")],
        );

        let station_map = StationMap::parse_lines([
            header.as_str(),
            station.as_str(),
            alias.as_str(),
            missing_alias.as_str(),
        ]);

        assert!(station_map.contains_name("Test Central"));
        assert!(station_map.contains_tiploc("TSTLOC"));
        assert!(station_map.contains_crs("TST"));
        assert_eq!(
            station_map.get_crs_of_name("Test Central"),
            Some(&"TST".to_string())
        );
        assert_eq!(
            station_map.get_crs_of_tiploc("TSTLOC"),
            Some(&"TST".to_string())
        );
        assert_eq!(
            station_map
                .get_name("Test Central")
                .unwrap()
                .alias
                .as_deref(),
            Some("Test C")
        );
        assert!(station_map.get_name("Unknown Station").is_none());
    }
}
