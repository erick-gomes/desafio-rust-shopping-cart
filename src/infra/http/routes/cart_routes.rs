use crate::infra::http::controllers::cart_controller::{CartController, SharedCartService};
use axum::{Router, routing::post};
use std::sync::Arc;

pub fn cart_routes(state: Arc<SharedCartService>) -> Router {
    Router::new()
        .route("/items", post(CartController::add_item))
        .with_state(state)
}
