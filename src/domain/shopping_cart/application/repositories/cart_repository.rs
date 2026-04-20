use std::future::Future;

use crate::{
    core::{errors::AppResult, unique_entity_id::UniqueEntityId},
    domain::shopping_cart::enterprise::entities::cart::Cart,
};

pub trait CartRepository: Send + Sync {
    fn get(&self, cart_id: UniqueEntityId) -> impl Future<Output = AppResult<Option<Cart>>> + Send;

    fn save(&self, cart: Cart) -> impl Future<Output = AppResult<()>> + Send;

    fn delete(&self, cart_id: UniqueEntityId) -> impl Future<Output = AppResult<bool>> + Send;
}
