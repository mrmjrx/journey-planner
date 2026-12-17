use crate::web::common::AppState;
use crate::web::station_route::format_member_stations;
use axum::extract::{Path, State};
use axum::response::IntoResponse;
use std::sync::Arc;

pub async fn cluster_route(
    Path(cluster_nlc): Path<String>,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    format_member_stations(
            state.get_station_clusters().get(&cluster_nlc).unwrap(),
            state.get_fare_graph()
        ).to_string()
}
