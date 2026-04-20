use crate::core::entity::Entity;
use crate::core::unique_entity_id::UniqueEntityId;

#[derive(Debug, Clone)]
pub struct SkuProps {
    pub product_id: UniqueEntityId,
    pub sku_code: String,
    pub color: String,
    pub size: String,
    pub stock_quantity: i32,
}

pub type Sku = Entity<SkuProps>;

impl Sku {
    pub fn create(props: SkuProps, id: Option<UniqueEntityId>) -> Self {
        Entity::new(props, id)
    }
}
