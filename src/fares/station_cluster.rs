use std::collections::HashMap;
use std::fs::read_to_string;
use crate::fares::FARE_FILE_VERSION;

fn clusters_date_in_range(line: &&str) -> bool {
    let year: &str = &line[13..17];

    year == "2999"
}

pub fn parse_clusters() -> HashMap<String, Vec<String>> {
    let mut clusters_hashmap: HashMap<String, Vec<String>> = HashMap::new();

    let file_text: String =
        read_to_string(format!("data/fares/{FARE_FILE_VERSION}.FSC")).expect("Unable to read clusters file");

    file_text
        .lines()
        .filter(|line: &&str| line.starts_with('R'))
        .filter(clusters_date_in_range)
        .for_each(|line: &str| {
            let cluster_nlc: &str = &line[1..5];

            if !clusters_hashmap.contains_key(cluster_nlc) {
                clusters_hashmap.insert(cluster_nlc.to_string(), Vec::new());
            }

            let member_nlc: String = line[5..9].to_string();

            clusters_hashmap
                .get_mut(cluster_nlc)
                .expect("Prev checked cluster_nlc in hashmap")
                .push(member_nlc.clone());
        });
    
    clusters_hashmap
}
