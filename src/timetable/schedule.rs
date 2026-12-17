mod schedule;
mod stop;

pub use schedule::Schedule;
pub use stop::ScheduleStop;

use crate::timetable::StationMap;
use crate::timetable::TIMETABLE_FILE_VERSION;
use chrono::Local;
use lazy_static::lazy_static;
use std::collections::HashMap;
use std::fs::read_to_string;
use std::str::FromStr;
use std::string::ToString;
use tracing::log::trace;
use tracing::{debug, info};

const TOC_BLACKLIST: [&str; 3] = ["ZZ", "TW", "LT"];

lazy_static! {
    static ref CUTOFF_STRING: String = Local::today().format("%y%m%d").to_string();
}

pub fn time_to_int(time: &str) -> u16 {
    let hour: u16 = u16::from_str(&time[0..2]).unwrap();
    let minutes: u16 = u16::from_str(&time[2..4]).unwrap();

    hour * 60 + minutes
}

pub fn time_to_int_opt(time: &str) -> Option<u16> {
    if time == "0000" {
        return None;
    }

    Some(time_to_int(time))
}

pub fn time_from_int(time: u16) -> String {
    let hour: u16 = time / 60;
    let minutes: u16 = time % 60;

    format!("{hour:0>2}:{minutes:0>2}")
}

fn line_dates_are_valid_at(line: &str, cutoff: &str) -> bool {
    let from_date: &str = &line[9..15];
    let to_date: &str = &line[15..21];

    cutoff <= to_date && cutoff >= from_date
}

pub fn make_schedule_map(station_map: &StationMap) -> HashMap<String, Schedule> {
    let timetable = read_to_string(format!("data/timetable/{TIMETABLE_FILE_VERSION}.MCA")).unwrap();

    make_schedule_map_from_lines(station_map, timetable.lines(), CUTOFF_STRING.as_str())
}

fn make_schedule_map_from_lines<'a>(
    station_map: &StationMap,
    lines: impl IntoIterator<Item = &'a str>,
    cutoff: &str,
) -> HashMap<String, Schedule> {
    let mut schedule_map: HashMap<String, Schedule> = HashMap::new();
    let mut current_schedule: Option<Schedule> = None;
    let mut assoc_sch = 0;

    for line in lines.into_iter().filter(|line: &&str| {
        line.starts_with("BS")
            || line.starts_with("BX")
            || line.starts_with('L')
            || line.starts_with("AA")
    }) {
        if line.starts_with("AA") {
            if line[15..21].gt("26016") || line[22..27].lt("260616") {
                continue;
            }

            assoc_sch += 1;

            let base_uid: String = line[3..9].to_string();
            let associated_uid: String = line[9..15].to_string();

            debug!("Association between {base_uid} and {associated_uid} ({assoc_sch})");
            continue;
        }

        if line.starts_with("BS") {
            if let Some(schedule) = current_schedule {
                schedule_map.insert(schedule.uid.clone(), schedule);
            }

            if !line_dates_are_valid_at(line, cutoff) {
                current_schedule = None;
                continue;
            }

            let route_uid: String = line[3..9].to_string();
            let days_ran: String = line[21..28].to_string();

            current_schedule = Some(Schedule::new_schedule(route_uid, days_ran));
            continue;
        }

        if current_schedule.is_none() {
            continue;
        }

        if line.starts_with("BX") {
            let toc_code: String = line[11..13].to_string();

            if TOC_BLACKLIST.contains(&toc_code.as_str()) {
                current_schedule = None;
                continue;
            }

            current_schedule
                .as_mut()
                .expect("Already ensured current_schedule is not None")
                .toc_code
                .replace(toc_code);
        }

        let location_tiploc: &str = line[2..9].trim();
        let platform: String; // always set in line match
        let mut dep_time: Option<u16> = None;
        let mut arr_time: Option<u16> = None;

        match &line[0..2] {
            "LO" => {
                dep_time = time_to_int_opt(&line[15..19]);

                platform = line[19..22].trim().to_string();
            }
            "LI" => {
                arr_time = time_to_int_opt(&line[25..29]);
                dep_time = time_to_int_opt(&line[29..33]);

                platform = line[33..36].trim().to_string();
            }
            "LT" => {
                arr_time = time_to_int_opt(&line[15..19]);

                platform = line[19..22].trim().to_string();
            }
            _ => continue,
        }

        if dep_time.is_none() && arr_time.is_none() {
            // filter for public stops
            continue;
        }

        let location_crs: String = if let Some(crs) = station_map.get_crs_of_tiploc(location_tiploc)
        {
            crs.clone()
        } else {
            trace!("Non-station schedule stop - {}", location_tiploc);
            continue;
        };

        let schedule_stop: ScheduleStop =
            ScheduleStop::new(location_crs, platform, dep_time, arr_time);

        current_schedule.as_mut().unwrap().stops.push(schedule_stop);
    }

    if let Some(schedule) = current_schedule {
        schedule_map.insert(schedule.uid.clone(), schedule);
    }

    info!("Collated {} schedules...", schedule_map.len());

    schedule_map
}

#[cfg(test)]
mod tests {
    use super::{
        line_dates_are_valid_at, make_schedule_map_from_lines, time_from_int, time_to_int,
        time_to_int_opt,
    };
    use crate::timetable::StationMap;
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

    fn station_map() -> StationMap {
        let header = "A timetable header".to_string();
        let origin = station_line("Origin", "ORIGIN", "ORG");
        let middle = station_line("Middle", "MIDDLE", "MID");
        let destination = station_line("Destination", "DEST", "DST");

        StationMap::parse_lines([
            header.as_str(),
            origin.as_str(),
            middle.as_str(),
            destination.as_str(),
        ])
    }

    fn basic_schedule(uid: &str, from: &str, to: &str) -> String {
        record(
            28,
            &[
                (0..2, "BS"),
                (3..9, uid),
                (9..15, from),
                (15..21, to),
                (21..28, "1111100"),
            ],
        )
    }

    fn bx(toc: &str) -> String {
        record(13, &[(0..2, "BX"), (11..13, toc)])
    }

    fn lo(tiploc: &str, departure: &str, platform: &str) -> String {
        record(
            22,
            &[
                (0..2, "LO"),
                (2..9, tiploc),
                (15..19, departure),
                (19..22, platform),
            ],
        )
    }

    fn li(tiploc: &str, arrival: &str, departure: &str, platform: &str) -> String {
        record(
            36,
            &[
                (0..2, "LI"),
                (2..9, tiploc),
                (25..29, arrival),
                (29..33, departure),
                (33..36, platform),
            ],
        )
    }

    fn lt(tiploc: &str, arrival: &str, platform: &str) -> String {
        record(
            22,
            &[
                (0..2, "LT"),
                (2..9, tiploc),
                (15..19, arrival),
                (19..22, platform),
            ],
        )
    }

    #[test]
    fn converts_timetable_times_to_and_from_minutes() {
        assert_eq!(time_to_int("0000"), 0);
        assert_eq!(time_to_int("2359"), 1439);
        assert_eq!(time_to_int("2400"), 1440);
        assert_eq!(time_to_int_opt("0000"), None);
        assert_eq!(time_to_int_opt("0915"), Some(555));
        assert_eq!(time_from_int(555), "09:15");
        assert_eq!(time_from_int(1440), "24:00");
    }

    #[test]
    fn accepts_only_schedule_dates_containing_the_cutoff() {
        let valid = basic_schedule("VALID1", "250101", "251231");
        let starts_late = basic_schedule("LATE01", "250102", "251231");
        let ends_early = basic_schedule("EARLY1", "250101", "250131");

        assert!(line_dates_are_valid_at(&valid, "250101"));
        assert!(!line_dates_are_valid_at(&starts_late, "250101"));
        assert!(!line_dates_are_valid_at(&ends_early, "250201"));
    }

    #[test]
    fn parses_origin_intermediate_and_terminal_stops() {
        let bs = basic_schedule("UID001", "240101", "261231");
        let toc = bx("GW");
        let origin = lo("ORIGIN", "0915", "1");
        let middle = li("MIDDLE", "0945", "0950", "2");
        let destination = lt("DEST", "1010", "3");
        let schedules = make_schedule_map_from_lines(
            &station_map(),
            [
                bs.as_str(),
                toc.as_str(),
                origin.as_str(),
                middle.as_str(),
                destination.as_str(),
            ],
            "250101",
        );

        let schedule = schedules.get("UID001").unwrap();
        assert_eq!(schedule.days_ran, "1111100");
        assert_eq!(schedule.toc_code.as_deref(), Some("GW"));
        assert_eq!(schedule.stops.len(), 3);

        assert_eq!(schedule.stops[0].stop_crs(), "ORG");
        assert_eq!(schedule.stops[0].platform(), "1");
        assert_eq!(schedule.stops[0].dep_time(), Some(555));
        assert_eq!(schedule.stops[0].arr_time(), None);

        assert_eq!(schedule.stops[1].stop_crs(), "MID");
        assert_eq!(schedule.stops[1].platform(), "2");
        assert_eq!(schedule.stops[1].arr_time(), Some(585));
        assert_eq!(schedule.stops[1].dep_time(), Some(590));

        assert_eq!(schedule.stops[2].stop_crs(), "DST");
        assert_eq!(schedule.stops[2].platform(), "3");
        assert_eq!(schedule.stops[2].arr_time(), Some(610));
        assert_eq!(schedule.stops[2].dep_time(), None);
    }

    #[test]
    fn excludes_invalid_schedules_and_blacklisted_operators() {
        let invalid = basic_schedule("OLD001", "230101", "231231");
        let invalid_stop = lo("ORIGIN", "0900", "1");
        let blacklisted = basic_schedule("BLOCK1", "240101", "261231");
        let blocked_toc = bx("ZZ");
        let blocked_stop = lo("ORIGIN", "0915", "1");
        let accepted = basic_schedule("KEEP01", "240101", "261231");
        let accepted_stop = lo("ORIGIN", "0930", "2");

        let schedules = make_schedule_map_from_lines(
            &station_map(),
            [
                invalid.as_str(),
                invalid_stop.as_str(),
                blacklisted.as_str(),
                blocked_toc.as_str(),
                blocked_stop.as_str(),
                accepted.as_str(),
                accepted_stop.as_str(),
            ],
            "250101",
        );

        assert!(!schedules.contains_key("OLD001"));
        assert!(!schedules.contains_key("BLOCK1"));
        assert_eq!(schedules.len(), 1);
        assert_eq!(schedules["KEEP01"].stops[0].dep_time(), Some(570));
    }

    #[test]
    fn excludes_each_blacklisted_operator() {
        for toc_code in ["ZZ", "TW", "LT"] {
            let bs = basic_schedule("BLOCK1", "240101", "261231");
            let toc = bx(toc_code);
            let stop = lo("ORIGIN", "0915", "1");

            let schedules = make_schedule_map_from_lines(
                &station_map(),
                [bs.as_str(), toc.as_str(), stop.as_str()],
                "250101",
            );

            assert!(schedules.is_empty(), "{toc_code} should be excluded");
        }
    }

    #[test]
    fn ignores_non_public_and_non_station_stops_without_dropping_the_schedule() {
        let bs = basic_schedule("UID002", "240101", "261231");
        let non_public = lo("ORIGIN", "0000", "1");
        let non_station = li("SIGNAL", "1010", "1012", "");
        let association = record(
            27,
            &[
                (0..2, "AA"),
                (3..9, "UID002"),
                (9..15, "CONN01"),
                (15..21, "000000"),
                (22..27, "99999"),
            ],
        );

        let schedules = make_schedule_map_from_lines(
            &station_map(),
            [
                bs.as_str(),
                non_public.as_str(),
                non_station.as_str(),
                association.as_str(),
            ],
            "250101",
        );

        assert_eq!(schedules.len(), 1);
        assert!(schedules["UID002"].stops.is_empty());
    }
}
