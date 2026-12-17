use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;
use crate::fares::FARE_FILE_VERSION;

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize, Hash)]
pub struct FareLocation {
    pub uic_code: String,
    pub nlc_code: String,
    pub crs_code: Option<String>,
    pub descriptor: String,
    pub fare_group: Option<String>,
    pub zone_code: Option<String>,
    pub long_name: String,
}

impl FareLocation {
    pub fn parse_from_line(line: &str) -> Self {
        let uic_code: String = line[2..9].to_string();

        let nlc_code: String = line[36..40].to_string();
        let crs_code_str: String = line[56..59].to_string();

        let crs_code_opt: Option<String> = if crs_code_str == "   " {
            None
        } else {
            Some(crs_code_str)
        };

        let descriptor: String = line[40..56].trim().to_string();

        let fare_group: Option<String> = match line[69..73].to_string() {
            group if group == nlc_code => None,
            group => Some(group),
        };

        let zone_code: Option<String> = if &line[83..85] == "  " {
            None
        } else {
            Some(line[79..83].to_string())
        };
        let long_name: String = line[144..204].trim().to_string();
        
        Self {
            uic_code,
            nlc_code,
            crs_code: crs_code_opt,
            descriptor,
            fare_group,
            zone_code,
            long_name,
        }
    }

    

    pub fn line_in_date_range(line: &&str) -> bool {
        let year: &str = &line[13..17];

        year > "2024"
    }

    pub fn fare_group_map(locations: &[Self]) -> HashMap<String, Vec<String>> {
        let mut group_map: HashMap<String, Vec<String>> = HashMap::new();

        let _: Vec<_> = locations
            .iter()
            .filter_map(|fare_location: &FareLocation| {
                let fare_group: String = fare_location.fare_group.clone()?;
                if !group_map.contains_key(&fare_group) {
                    group_map.insert(fare_group.clone(), Vec::new());
                }

                group_map
                    .get_mut(&fare_group)
                    .expect("Ensured group_map contains fare group")
                    .push(fare_location.nlc_code.clone());

                Some(())
            })
            .collect();

        group_map
    }
}

pub fn parse_fare_locations() -> Vec<FareLocation> {
    let file_text: String = read_to_string(format!("data/fares/{FARE_FILE_VERSION}.LOC")).unwrap();
    
    let mut seen_nlc_codes: HashSet<String> = HashSet::new();
    
    file_text
        .lines()
        .filter(|line: &&str| line.starts_with("RL"))
        .filter(FareLocation::line_in_date_range)
        .filter(|line: &&str| {
            let nlc_code: Option<&str> = line.get(36..40);
            
            nlc_code.is_some_and(|code: &str| seen_nlc_codes.insert(code.to_string()))
        })
        .map(FareLocation::parse_from_line)
        .collect()
}