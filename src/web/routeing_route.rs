use axum::extract::Path;
use axum::response::IntoResponse;

pub async fn routeing_route(
    Path((from_crs, to_crs)): Path<(String, String)>
) -> impl IntoResponse {

}