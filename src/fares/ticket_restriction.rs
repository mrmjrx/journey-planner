use crate::fares::FARE_FILE_VERSION;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

static DEPRECATED_RECORD_TYPES: [&str; 3] = ["SP", "EC", "SE"];

struct TicketRestriction {}

pub fn parse_restrictions() {
    let mut ticket_desc: HashMap<String, Vec<String>> = HashMap::new();

    let ticket_restrictions: HashMap<String, Vec<String>> =
        read_to_string(format!("data/fares/{FARE_FILE_VERSION}.RST"))
            .unwrap()
            .par_lines()
            .filter(|line: &&str| &line[3..4] == "C")
            .fold(
                HashMap::new,
                |mut acc: HashMap<String, Vec<String>>, line: &str| {
                    let restriction_code: &str = &line[4..6];
                    acc.entry(restriction_code.to_string())
                        .or_default()
                        .push(line.to_string());
                    acc
                },
            )
            .reduce(
                HashMap::new,
                |mut l_map: HashMap<String, Vec<String>>,
                 mut r_map: HashMap<String, Vec<String>>| {
                    for (restriction_code, text) in r_map.drain() {
                        l_map.entry(restriction_code).or_default().extend(text);
                    }
                    l_map
                }
            );
}

