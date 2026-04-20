use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::Deserialize;
use std::sync::Arc;

use crate::core::errors::AppError;
use crate::core::unique_entity_id::UniqueEntityId;
use crate::domain::shopping_cart::application::services::cart_service::CartService;
use crate::infra::database::postgres::repositories::cart_repository::PgCartRepository;
use crate::infra::database::postgres::repositories::product_repository::PgProductRepository;
use crate::infra::http::presenters::cart_presenter::CartPresenter;

#[derive(Deserialize)]
pub struct AddItemRequest {
    pub cart_id: Option<String>,
    pub user_id: Option<String>,
    pub sku_id: String,
    pub quantity: u32,
}

pub type SharedCartService = CartService<PgCartRepository, PgProductRepository>;

pub struct CartController;

impl CartController {
    pub async fn add_item(
        State(service): State<Arc<SharedCartService>>,
        Json(payload): Json<AddItemRequest>,
    ) -> impl IntoResponse {
        let cart_id = payload.cart_id.map(|id| UniqueEntityId::new(Some(id)));
        let user_id = payload.user_id.map(|id| UniqueEntityId::new(Some(id)));
        let sku_id = UniqueEntityId::new(Some(payload.sku_id));

        match service
            .add_product_to_cart(cart_id, user_id, sku_id, payload.quantity)
            .await
        {
            Ok(cart) => (StatusCode::OK, Json(CartPresenter::to_http(cart))).into_response(),
            Err(err) => {
                let status = match err {
                    AppError::NotFound => StatusCode::NOT_FOUND,
                    _ => StatusCode::INTERNAL_SERVER_ERROR,
                };
                (status, Json(err.to_string())).into_response()
            }
        }
    }
}
