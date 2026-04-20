use super::cart_item::CartItem;
use chrono::{DateTime, Utc};

use crate::core::{entity::Entity, unique_entity_id::UniqueEntityId};

#[derive(Debug, Clone)]
pub enum CartStatus {
    Active,
    Abandoned,
    Converted,
    Merged,
}

impl CartStatus {
    pub fn value(&self) -> &str {
        match self {
            CartStatus::Active => "active",
            CartStatus::Abandoned => "abandoned",
            CartStatus::Converted => "converted",
            CartStatus::Merged => "merged",
        }
    }
}
#[derive(Debug, Clone)]
pub struct CartProps {
    pub user_id: Option<UniqueEntityId>,
    pub status: CartStatus,
    pub currency: String,
    pub items: Vec<CartItem>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub type Cart = Entity<CartProps>;

impl Cart {
    pub fn create(props: CartProps, id: Option<UniqueEntityId>) -> Self {
        Entity::new(props, id)
    }
}
