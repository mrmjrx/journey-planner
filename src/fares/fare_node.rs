use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::fares::FareLocation;


#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct HopTicket {
    pub fare_amount: u32,
    pub flow_id: String,
}

impl HopTicket {
    pub fn new(fare_amount: u32, flow_id: String) -> Self {
        Self {
            fare_amount,
            flow_id
        }
    }
}


#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct FareNode {
    pub fare_location: FareLocation,
    pub fares_from_location: HashMap<String, HopTicket>
}

impl FareNode {
    pub fn from_fare_location(fare_location: FareLocation) -> Self {
        Self {
            fare_location,
            fares_from_location: HashMap::new()
        }
    }

    pub fn get_displayable_code(&self) -> String {
        let nlc_code: String = self.fare_location.nlc_code.clone();

        self.fare_location.crs_code.clone().unwrap_or(nlc_code)
    }

    pub fn get_station_name(&self) -> String {
        self.fare_location.long_name.clone()
    }
    
    pub fn get_displayable_name(&self) -> String {
        let display_code: String = match self.fare_location.crs_code.clone() {
            Some(crs_code) => format!("{crs_code}/{}", self.fare_location.nlc_code),
            None => self.fare_location.nlc_code.clone()
        };
        
        format!("{} [{display_code}]", self.get_station_name())
    }
}

pub fn expand_fare_group_fares<'a>(
    origin_nlc: &'a str,
    dest_nlc: &'a str,
    fare_groups: &HashMap<String, Vec<String>>,
) -> Vec<(String, String)> {
    if let Some(nlc_codes) = fare_groups.get(origin_nlc) {
        return nlc_codes
            .iter()
            .flat_map(|nlc_code: &String| expand_fare_group_fares(nlc_code, dest_nlc, fare_groups))
            .collect()
    }

    if let Some(nlc_codes) = fare_groups.get(dest_nlc) {
        return nlc_codes
            .iter()
            .flat_map(|nlc_code: &String| expand_fare_group_fares(origin_nlc, nlc_code, fare_groups))
            .collect()
    }

    vec![(origin_nlc.to_string(), dest_nlc.to_string())]
}