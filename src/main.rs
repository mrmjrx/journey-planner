#![warn(clippy::pedantic)]
#![allow(dead_code)]

mod fares;
mod timetable;
mod web;
mod priority_queue;
mod util;
mod routing;

use crate::fares::FareGraph;
use axum::extract::State;
use axum::http::Method;
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;
use axum::{Json, Router, routing::get};
use std::sync::Arc;
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeFile;
use tower_http::trace;
use tower_http::trace::TraceLayer;
use tracing::Level;
use web::common::AppState;

use crate::web::{cluster_route, fare_route, routeing_route, station_route};

const PORT: u32 = 3000;

async fn debug_route(State(app_state): State<Arc<AppState>>) -> impl IntoResponse {
    let fare_nodes: &FareGraph = app_state.get_fare_graph();
    Json(fare_nodes.clone())
}

#[tokio::main]
async fn main() {


    return;
    tracing_subscriber::fmt()
        .with_max_level(Level::TRACE)
        .with_target(false)
        .compact()
        .init();

    let app_state: Arc<AppState> = Arc::new(AppState::new());

    // build our application with a single route
    let app: Router = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/info", get(debug_route))
        .route("/api/route/{origin_nlc}/{dest_nlc}", get(fare_route))
        .route("/stn/{station_nlc}", get(station_route))
        .route("/cluster/{cluster_nlc}", get(cluster_route))
        .route("/routing/{origin_crs}/{dest_crs}", get(routeing_route))
        .route_service("/route", ServeFile::new("pages/route.html"))
        .layer(
            TraceLayer::new_for_http()
                .on_request(trace::DefaultMakeSpan::new().level(Level::INFO))
                .on_response(trace::DefaultOnResponse::new().level(Level::INFO))
                .on_request(trace::DefaultOnRequest::new().level(Level::INFO)),
        )
        .layer(
            CorsLayer::new()
                .allow_methods([Method::GET])
                .allow_headers([CONTENT_TYPE])
                .allow_origin(Any),
        )
        .with_state(app_state);

    // run our app with hyper, listening globally on port 3000
    let listener: TcpListener = TcpListener::bind(format!("0.0.0.0:{PORT}")).await.unwrap();

    tracing::info!("Listening on port {PORT}");

    axum::serve(listener, app).await.unwrap();
}
