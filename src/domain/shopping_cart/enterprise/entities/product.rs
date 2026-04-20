use crate::core::entity::Entity;
use crate::core::unique_entity_id::UniqueEntityId;

#[derive(Debug, Clone)]
pub struct ProductProps {
    pub name: String,
    pub description: String,
    pub category: String,
}

pub type Product = Entity<ProductProps>;

impl Product {
    pub fn create(props: ProductProps, id: Option<UniqueEntityId>) -> Self {
        Entity::new(props, id)
    }
}
