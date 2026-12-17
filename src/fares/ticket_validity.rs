use crate::fares::FARE_FILE_VERSION;
use crate::util::WeekDay;
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs::read_to_string;
use std::str::FromStr;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct TicketValidity {
    pub(crate) description: String,
    out_days: u8,
    out_months: u8,
    ret_days: u8,
    ret_months: u8,
    ret_after_days: u8,
    ret_after_months: u8,
    ret_after_day: Option<WeekDay>,
}

impl TicketValidity {
    pub fn get_ticket_validities() -> HashMap<String, TicketValidity> {
        read_to_string(format!("data/fares/{FARE_FILE_VERSION}.TVL"))
            .unwrap()
            .par_lines()
            .filter(|line: &&str| !line.starts_with('/'))
            .flat_map(|line: &str| {
                Some((
                    line[0..2].to_string(),
                    TicketValidity {
                        description: line[18..38].to_string(),
                        out_days: u8::from_str(&line[38..40]).ok()?,
                        out_months: u8::from_str(&line[40..42]).ok()?,
                        ret_days: u8::from_str(&line[42..44]).ok()?,
                        ret_months: u8::from_str(&line[44..46]).ok()?,
                        ret_after_days: u8::from_str(&line[46..48]).ok()?,
                        ret_after_months: u8::from_str(&line[48..50]).ok()?,
                        ret_after_day: WeekDay::from_two_letter_code_opt(&line[50..52]),
                    },
                ))
            })
            .collect()
    }
}
