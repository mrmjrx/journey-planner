use crate::fares::{FareGraph, FareNode, HopTicket};
use crate::priority_queue::{PriorityNode, PriorityQueue};
use std::collections::HashMap;
use tracing::log::trace;

/// `HashMap` where key is `dest_nlc` and value is (`hop_ticket`, `prev_hop_nlc`)
pub type RouteFinder = HashMap<String, (HopTicket, String)>;

#[allow(clippy::unnecessary_wraps)]
pub fn get_cheapest_distances(
    fare_graph: &FareGraph,
    origin: &str,
    dest: Option<&str>,
) -> Option<RouteFinder> {
    assert!(dest.is_none_or(|dest_nlc: &str| fare_graph.contains_key(dest_nlc)));

    let origin_node: &FareNode = fare_graph.get(origin).expect("Invalid origin node");

    let mut priority_queue: PriorityQueue<FareGraphNode> = PriorityQueue::new();

    for (stop_nlc, hop_ticket) in &origin_node.fares_from_location {
        priority_queue.enqueue_or_decrease_value(FareGraphNode::new(
            stop_nlc.clone(),
            origin.to_string(),
            hop_ticket.fare_amount,
            hop_ticket.clone(),
        ));
    }

    let mut route_finder: RouteFinder = HashMap::new();

    while !dest
        .as_ref()
        .is_some_and(|dest_nlc: &&str| route_finder.contains_key(*dest_nlc))
        && let Some(node_details) = priority_queue.dequeue()
    {
        let FareGraphNode {
            station_nlc_code: stn_nlc,
            total_fare: cumulative_fare,
            prev_path_nlc_code: prev_nlc,
            hop_ticket,
        } = node_details;

        route_finder.insert(stn_nlc.clone(), (hop_ticket, prev_nlc));

        let curr_station_fare_node: &FareNode = fare_graph
            .get(&stn_nlc)
            .expect("All nodes from the PriorityQueue should be in the FareGraph");
        for (next_stop, next_hop_ticket) in &curr_station_fare_node.fares_from_location {
            priority_queue.enqueue_or_decrease_value(FareGraphNode::new(
                next_stop.clone(),
                stn_nlc.clone(),
                cumulative_fare + next_hop_ticket.fare_amount,
                next_hop_ticket.clone(),
            ));
        }
    }

    trace!("route_finder generated");
    Some(route_finder)
}

pub fn print_route_finder(
    fare_graph: &FareGraph,
    route_finder: &HashMap<String, (u32, String)>,
    origin_nlc: &str,
) {
    for (dest_nlc, (total_fare, prev_station)) in route_finder {
        let dest_name: String = fare_graph.get(dest_nlc).unwrap().get_station_name();
        let dest_code: String = fare_graph.get(dest_nlc).unwrap().get_displayable_code();

        let mut route: Vec<&String> = Vec::from([dest_nlc, prev_station]);
        while route.last().is_some_and(|last_nlc| last_nlc != &origin_nlc) {
            let last_nlc: &String = route.last().unwrap();
            route.push(&route_finder.get(last_nlc).unwrap().1);
        }

        println!(
            "{dest_name} ({dest_code}): [{total_fare}] {}",
            route
                .into_iter()
                .rev()
                .map(|nlc_code: &String| fare_graph.get(nlc_code).unwrap().get_displayable_code())
                .collect::<Vec<_>>()
                .join(" -> ")
        );
    }
}

#[derive(Debug, Eq, PartialEq, Hash, Clone)]
pub struct FareGraphNode {
    pub station_nlc_code: String,
    pub prev_path_nlc_code: String,
    pub total_fare: u32,
    pub hop_ticket: HopTicket,
}

impl FareGraphNode {
    pub fn new(dest_nlc: String, prev_nlc: String, total_fare: u32, hop_ticket: HopTicket) -> Self {
        Self {
            station_nlc_code: dest_nlc,
            prev_path_nlc_code: prev_nlc,
            total_fare,
            hop_ticket,
        }
    }
}

impl PriorityNode for FareGraphNode {
    fn get_key(&self) -> &str {
        &self.station_nlc_code
    }

    fn get_path_cost(&self) -> u32 {
        self.total_fare
    }
}
