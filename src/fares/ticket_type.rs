use crate::fares::FARE_FILE_VERSION;
use chrono::{NaiveDateTime, Datelike, Local, NaiveDate};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;
use std::sync::LazyLock;
use crate::fares::ticket_validity::TicketValidity;

static YEAR_STR: LazyLock<String> = LazyLock::new(|| Local::now().year().to_string());

#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize, Hash)]
pub enum TicketDuration {
    Single,
    Return,
    Season,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize, Hash)]
pub enum TicketClass {
    First,
    Standard,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct TicketType {
    ticket_code: String,
    description: String,
    validity_code: String,
    discount_category: String,
    ticket_duration: TicketDuration,
    class: TicketClass,

    validity_desc: String
}

impl TicketType {
    pub(crate) fn get_anytime_ticket_codes() -> HashSet<String> {
        Self::get_ticket_types()
            .values()
            .filter(|ticket_type: &&TicketType| ticket_type.is_anytime_single())
            .map(|ticket_type: &TicketType| ticket_type.ticket_code.clone())
            .collect()
    }
}

impl TicketType {
    pub fn parse_line(line: &str, validities: &HashMap<String, TicketValidity>) -> Option<Self> {
        let ticket_code: String = line[1..4].to_string();
        let description: String = line[77..97].trim_end().to_string();
        let validity_code: String = line[75..77].to_string();
        let discount_category: String = line[111..113].trim_end().to_string();

        let ticket_class: TicketClass =
            match line.get(43..43).expect("All lines should conform to spec") {
                "1" => TicketClass::First,
                "2" => TicketClass::Standard,
                _ => return None,
            };

        let ticket_duration: TicketDuration =
            match line.get(44..44).expect("All lines should conform to spec") {
                "N" => TicketDuration::Season,
                "R" => TicketDuration::Return,
                "S" => TicketDuration::Single,
                _ => return None,
            };

        Some(Self {
            ticket_code,
            description,
            validity_desc: validities.get(&validity_code)?.description.clone(),
            validity_code,
            ticket_duration,
            class: ticket_class,
            discount_category,
        })
    }

    pub fn line_is_valid_ticket(line: &&str) -> bool {
        let year_str: &str = YEAR_STR.as_str();
        let start_year: &str = &line[8..12];

        if year_str >= start_year && start_year != "2999" {
            return false;
        }

        let end_date: NaiveDate = NaiveDate::parse_from_str(&line[4..12], "%d%m%Y").unwrap();

        if end_date <= Local::now().date_naive() {
            return false;
        }

        if &line[43..44] == "9" {
            return false;
        }

        if &line[57..60] > "001" {
            return false;
        }

        if &line[60..63] != "001" {
            return false;
        }

        true
    }

    pub fn is_anytime_single(&self) -> bool {
        self.description == "ANYTIME DAY S"
    }

    pub fn get_ticket_types() -> HashMap<String, TicketType> {
        let validities = TicketValidity::get_ticket_validities();

        read_to_string(format!("data/fares/{FARE_FILE_VERSION}.TTY"))
            .unwrap()
            .par_lines()
            .filter(|line: &&str| line.starts_with('R'))
            .filter(Self::line_is_valid_ticket)
            .flat_map(|line: &str| TicketType::parse_line(line, &validities))
            .map(|ticket_type: TicketType| (ticket_type.ticket_code.clone(), ticket_type))
            .collect()
    }
}
