use crate::fares::FareLocation;
use crate::fares::route::{RouteFinder, get_cheapest_distances};
use crate::timetable::{TrainHop, TrainRoute, get_fastest_route};
use crate::web::common::{AppState, Connection, JsonRoute, Station};
use axum::Json;
use axum::extract::{Path, State};
use axum::response::IntoResponse;
use serde_json::json;
use std::sync::Arc;
use tracing::log::trace;

type FareRouting = Vec<(String, String, u32)>;

fn route_finder_to_fare_routing(
    origin_nlc: &str,
    dest_nlc: &str,
    route_finder: &RouteFinder,
) -> FareRouting {
    let mut fare_routing: FareRouting = Vec::new();
    let mut curr_dest_nlc: &str = dest_nlc;

    while curr_dest_nlc != origin_nlc {
        let (hop_ticket, hop_origin) = route_finder.get(curr_dest_nlc).unwrap();
        fare_routing.insert(
            0,
            (
                hop_origin.clone(),
                curr_dest_nlc.to_string(),
                hop_ticket.fare_amount,
            ),
        );

        curr_dest_nlc = hop_origin;
    }

    fare_routing
}

pub async fn fare_route(
    Path((origin_nlc, dest_nlc)): Path<(String, String)>,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    let route_finder: RouteFinder =
        get_cheapest_distances(state.get_fare_graph(), &origin_nlc, Some(&dest_nlc)).unwrap();
    trace!("route_finder={route_finder:#?}");

    let fare_route: FareRouting =
        route_finder_to_fare_routing(&origin_nlc, &dest_nlc, &route_finder);
    let total_fare: u32 = fare_route.iter().map(|(_, _, fare)| fare).sum();

    let mut response: Vec<JsonRoute> = Vec::new();
    let mut dep_time: u16 = 540;

    trace!("Fare route generated... - {:?}", fare_route);
    trace!("Fare = {total_fare}p");

    for (from_nlc, to_nlc, fare) in fare_route {
        let from_station: &FareLocation =
            &state.get_fare_graph().get(&from_nlc).unwrap().fare_location;

        let to_station: &FareLocation = &state.get_fare_graph().get(&to_nlc).unwrap().fare_location;
        let to_crs: String = to_station.crs_code.clone().unwrap();

        let timetable_route: TrainRoute = get_fastest_route(
            state.get_timetable_station_map(),
            state.get_schedule_map(),
            from_station.crs_code.as_ref().unwrap(),
            &to_crs,
            1,
            dep_time,
        );

        trace!("timetable_route = {timetable_route:#?}");

        dep_time = timetable_route.last().unwrap().get_arr_time()
            + u16::from(
                state
                    .get_timetable_station_map()
                    .get_crs(&to_crs)
                    .unwrap()
                    .min_change_time,
            );

        response.push(JsonRoute {
            origin: Station::from_fare_station(from_station),
            dest: Station::from_fare_station(to_station),
            connections: timetable_route
                .into_iter()
                .map(|hop: TrainHop| {
                    Connection::from_train_hop(
                        &hop,
                        state.get_schedule_map(),
                        state.get_timetable_station_map(),
                        state.get_toc_name_map(),
                    )
                })
                .collect(),
            cost: fare,
        });
    }

    Json(json!(response))
}
