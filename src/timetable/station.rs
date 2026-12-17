use crate::timetable::schedule::Schedule;
use std::collections::HashMap;
use std::str::FromStr;

/// (`days_ran`, `schedule_uid`, `stop_index`, `is_arrival`), where `days_ran` is a string that functions as a bit-mask
type ScheduleReference = (String, String, usize, bool);

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct TimetableStation {
    pub station_name: String,
    pub tiploc_code: String,
    pub crs_code: String,
    pub min_change_time: u8,
    pub alias: Option<String>,
    pub specific_change_times: Option<HashMap<(String, String), u8>>, // TOC specific
    pub scheduled_trains: HashMap<u16, Vec<ScheduleReference>>,
}

impl TimetableStation {
    pub fn parse_from_line(line: &str) -> Self {
        let station_name: String = line[5..31].trim().to_string();
        let tiploc_code: String = line[36..43].trim().to_string();
        let crs_code: String = line[49..52].to_string();
        let min_change_time: u8 = u8::from_str(&line[63..65].replace(' ', "0")).unwrap();

        Self {
            station_name,
            tiploc_code,
            min_change_time,
            crs_code,
            alias: None,
            specific_change_times: None,
            scheduled_trains: HashMap::new(),
        }
    }

    pub fn apply_schedule_stop(
        &mut self,
        time: u16,
        schedule: &Schedule,
        stop_index: usize,
        is_arrival: bool,
    ) {
        self.scheduled_trains.entry(time).or_default().push((
            schedule.days_ran.clone(),
            schedule.uid.clone(),
            stop_index,
            is_arrival,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::TimetableStation;
    use std::ops::Range;

    fn record(length: usize, fields: &[(Range<usize>, &str)]) -> String {
        let mut line = vec![b' '; length];

        for (range, value) in fields {
            assert!(range.start + value.len() <= range.end);
            line[range.start..range.start + value.len()].copy_from_slice(value.as_bytes());
        }

        String::from_utf8(line).unwrap()
    }

    #[test]
    fn parses_fixed_width_station_fields() {
        let line = record(
            65,
            &[
                (0..1, "A"),
                (5..31, "  Test Central  "),
                (36..43, "TSTLOC"),
                (49..52, "TST"),
                (63..65, " 4"),
            ],
        );

        let station = TimetableStation::parse_from_line(&line);

        assert_eq!(station.station_name, "Test Central");
        assert_eq!(station.tiploc_code, "TSTLOC");
        assert_eq!(station.crs_code, "TST");
        assert_eq!(station.min_change_time, 4);
        assert!(station.alias.is_none());
        assert!(station.scheduled_trains.is_empty());
    }
}
