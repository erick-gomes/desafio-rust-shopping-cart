use std::future::Future;

use crate::{
    core::{
        errors::AppResult,
        unique_entity_id::UniqueEntityId,
    },
    domain::shopping_cart::enterprise::entities::product::Product,
};

pub trait ProductRepository: Send + Sync {
    fn find_by_sku(&self, sku_id: UniqueEntityId) -> impl Future<Output = AppResult<Option<Product>>> + Send;
}