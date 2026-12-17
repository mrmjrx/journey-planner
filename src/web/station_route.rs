use crate::fares::{FareGraph, FareNode};
use crate::web::common::AppState;
use axum::extract::{Path, State};
use axum::response::IntoResponse;
use std::sync::Arc;

pub(super) fn format_member_stations(nlc_codes: &[String], fare_graph: &FareGraph) -> String {
    nlc_codes
        .iter()
        .filter_map(|nlc_code: &String| fare_graph.get(nlc_code))
        .map(FareNode::get_displayable_name)
        .map(|name: String| format!("    - {name}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[allow(clippy::unused_async)]
pub async fn station_route(
    Path(station_nlc): Path<String>,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    let fare_graph: &FareGraph = state.get_fare_graph();

    let fare_node: &FareNode = fare_graph.get(&station_nlc).unwrap();

    let mut station_header: String = fare_node.get_displayable_name();
    let mut station_details: String = String::new();

    if let Some(group_members) = state.get_fare_groups().get(&station_nlc) {
        station_header.push_str(" [GROUP]");
        station_details.push_str(
            format!(
                "Group Details: \n{}\n\n",
                format_member_stations(group_members, fare_graph)
            )
            .as_str(),
        );
    }

    if let Some(cluster_members) = state.get_station_clusters().get(&station_nlc) {
        station_header.push_str(" [CLUSTER]");

        station_details.push_str(
            format!(
                "Group Details: \n{}\n\n",
                format_member_stations(cluster_members, fare_graph)
            )
            .as_str(),
        );
    }

    let contained_clusters: Vec<String> = state
        .get_station_clusters()
        .iter()
        .filter(|(_, contained_stations)| contained_stations.contains(&station_nlc))
        .map(|(cluster_nlc, contained_stations)| format!("    - {cluster_nlc} ({})", contained_stations.len()))
        .collect();

    let contained_groups: Vec<String> = state
        .get_fare_groups()
        .iter()
        .filter(|(_, contained_stations)| contained_stations.contains(&station_nlc))
        .map(|(group_nlc, contained_stations)| format!("    - {group_nlc} ({})", contained_stations.len()))
        .collect();

    station_details.push_str(
        format!(
            "Contained Groups:\n{}\n\nContained Clusters:\n{}\n\n",
            contained_groups.join("\n"),
            contained_clusters.join("\n")
        )
        .as_str(),
    );

    station_details.push_str(
        format!(
            "Fares from Location:\n{}",
            fare_node
                .fares_from_location
                .iter()
                .map(|(dest, hop_ticket)| format!(
                    "    -> {}   *£{:.2}*",
                    fare_graph.get(dest).unwrap().get_displayable_name(),
                    f64::from(hop_ticket.fare_amount) / 100.0
                ))
                .collect::<Vec<_>>()
                .join("\n")
        )
        .as_str(),
    );

    format!("{station_header}\n---\n{station_details}")
}
