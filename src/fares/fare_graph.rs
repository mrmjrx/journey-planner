use crate::fares::ticket_type::TicketType;
use crate::fares::{FareLocation, FareNode, Flow, HopTicket};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// In form (`nlc_code`, `fare_node`)
pub type FareGraph = HashMap<String, FareNode>;

type GroupMap = HashMap<String, Vec<String>>;

type PointFareMap = HashMap<(String, String), HopTicket>;

pub fn build_point_fare_map(
    flow_map: &HashMap<String, Flow>,
    fare_groups: GroupMap,
    clusters: GroupMap,
) -> PointFareMap {
    let mut point_fare_map: HashMap<(String, String), HopTicket> = HashMap::new();
    let anytime_fare_ticket_codes: HashSet<String> =
        TicketType::get_anytime_ticket_codes().into_iter().collect();

    let mut group_map: GroupMap = fare_groups;
    group_map.extend(clusters);

    for flow in flow_map.values() {
        let fare_amount: u32 = match flow
            .fares
            .iter()
            .filter(|(ticket_code, _)| anytime_fare_ticket_codes.contains(*ticket_code))
            .map(|(_, fare)| fare)
            .min()
        {
            Some(amount) => *amount,
            None => continue,
        };

        let is_bidirectional: bool = flow.is_bidirectional;
        let hop_ticket: HopTicket = HopTicket::new(fare_amount, flow.id.clone());

        for ((origin, dest), hop_ticket) in
            to_point_fares(&flow.origin, &flow.destination, hop_ticket, &group_map)
        {
            if let Some(old_hop_ticket) = point_fare_map.get(&(origin.clone(), dest.clone())) {
                if old_hop_ticket.fare_amount < fare_amount {
                    continue; // if cheaper fare already found, do not update
                }
            }

            if !is_bidirectional {
                point_fare_map.insert((origin, dest), hop_ticket);
                continue;
            }

            point_fare_map.insert((origin.clone(), dest.clone()), hop_ticket.clone());

            if let Some(old_hop_ticket) = point_fare_map.get(&(dest.clone(), origin.clone())) {
                if old_hop_ticket.fare_amount < fare_amount {
                    continue; // if cheaper fare already found, do not update
                }
            }

            point_fare_map.insert((dest, origin), hop_ticket);
        }
    }

    point_fare_map
}

fn to_point_fares<'a>(
    origin: &'a str,
    dest: &'a str,
    hop_ticket: HopTicket,
    group_map: &GroupMap,
) -> Vec<((String, String), HopTicket)> {
    if let Some(contained_stations) = group_map.get(origin) {
        return contained_stations
            .iter()
            .flat_map(|origin_station: &String| {
                to_point_fares(origin_station, dest, hop_ticket.clone(), group_map)
            })
            .collect();
    }

    if let Some(contained_stations) = group_map.get(dest) {
        return contained_stations
            .iter()
            .flat_map(|dest_station: &String| {
                to_point_fares(origin, dest_station, hop_ticket.clone(), group_map)
            })
            .collect();
    }

    vec![((origin.to_string(), dest.to_string()), hop_ticket)]
}

pub fn build_fare_graph(
    all_fare_locations: Vec<FareLocation>,
    flow_map: &HashMap<String, Flow>,
    fare_groups: GroupMap,
    clusters: GroupMap,
) -> FareGraph {
    let point_fare_map: PointFareMap = build_point_fare_map(flow_map, fare_groups, clusters);
    tracing::info!("Build point fare map...");

    let all_fare_locations: HashMap<String, FareLocation> = all_fare_locations
        .into_iter()
        .map(|fare_location: FareLocation| (fare_location.nlc_code.clone(), fare_location))
        .collect();

    let fare_nodes: RefCell<HashMap<String, HashMap<String, HopTicket>>> = RefCell::new(
        all_fare_locations
            .keys()
            .map(|nlc_code: &String| (nlc_code.clone(), HashMap::new()))
            .collect(),
    );

    for ((origin, dest), hop_ticket) in point_fare_map {
        fare_nodes.borrow_mut().entry(origin).and_modify(
            |fares_from_location: &mut HashMap<String, HopTicket>| {
                fares_from_location.insert(dest, hop_ticket);
            },
        );
    }

    fare_nodes
        .take()
        .into_iter()
        .map(|(nlc_code, fares): (String, HashMap<String, HopTicket>)| {
            (
                nlc_code.clone(),
                FareNode {
                    fare_location: all_fare_locations
                        .get(&nlc_code)
                        .expect("NLC Code created from location's keys")
                        .clone(),
                    fares_from_location: fares,
                },
            )
        })
        .collect()
}
