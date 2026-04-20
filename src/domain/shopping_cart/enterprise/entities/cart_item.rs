use chrono::{DateTime, Utc};

use crate::core::entity::Entity;
use crate::core::unique_entity_id::UniqueEntityId;

#[derive(Debug, Clone)]
pub struct CartItemProps {
    pub sku_id: UniqueEntityId,
    pub product_id: UniqueEntityId,
    pub quantity: u32,
    pub unit_price_cents: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub type CartItem = Entity<CartItemProps>;

impl CartItem {
    pub fn create(props: CartItemProps, id: Option<UniqueEntityId>) -> Self {
        Entity::new(props, id)
    }
}
