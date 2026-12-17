use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::read_to_string;
use crate::fares::FARE_FILE_VERSION;

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct Flow {
    pub id: String,
    pub origin: String,
    pub destination: String,
    pub route_code: String,
    pub is_bidirectional: bool,
    pub fares: HashMap<String, u32>,
}

impl Flow {
    pub fn parse_from_line(line: &str) -> Self {
        let flow_id: String = line[42..49].to_string();
        let origin: String = line[2..6].to_string();
        let destination: String = line[6..10].to_string();
        let route_code: String = line[10..15].to_string();

        let is_bidirectional: bool = &line[19..20] == "R";

        Self {
            id: flow_id,
            origin,
            destination,
            route_code,
            is_bidirectional,
            fares: HashMap::new(),
        }
    }
}

pub fn make_flow_map() -> HashMap<String, Flow> {

    let file_text: String = read_to_string(format!("data/fares/{FARE_FILE_VERSION}.FFL")).unwrap();

    let mut flow_map: HashMap<String, Flow> = file_text
        .lines()
        .filter(|line: &&str| line.starts_with("RF"))
        .filter(|line: &&str| &line[18..19] == "A")
        .filter(|line: &&str| &line[15..18] == "000")
        .map(Flow::parse_from_line)
        .map(|flow: Flow| (flow.id.clone(), flow))
        .collect();

    for line in file_text
        .lines()
        .filter(|line: &&str| line.starts_with("RT"))
        .filter(|line: &&str| &line[20..22] == "  ") // Ensures no restriction code
    {
        let flow_id: String = line[2..9].to_string();
        let ticket_code: String = line[9..12].to_string();
        let ticket_price_pence: u32 = line[12..20].parse::<u32>().unwrap();

        let flow: &mut Flow = match flow_map.get_mut(&flow_id) {
            None => continue,
            Some(flow) => flow
        };
        
        if flow.fares.contains_key(&ticket_code) {
            tracing::error!(
                "Flow contains multiple fares for same ticket code: flow_id={flow_id}; \
                ticket_code={ticket_code}; ticket_price={:.2}",
                f64::from(ticket_price_pence) / 100.0
            );
            continue;
        }

        flow.fares.insert(ticket_code, ticket_price_pence);
    }

    flow_map
}


