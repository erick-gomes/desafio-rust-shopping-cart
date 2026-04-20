use uuid::Uuid;

use crate::core::unique_entity_id::UniqueEntityId;
use crate::domain::shopping_cart::enterprise::entities::cart_item::{CartItem, CartItemProps};
use crate::infra::database::postgres::schemas::cart_item_schema::CartItemSchema;

pub struct CartItemMapper;

impl CartItemMapper {
    pub fn to_persistence(domain: &CartItem, cart_id: Uuid) -> CartItemSchema {
        CartItemSchema {
            id: Uuid::parse_str(domain.id().value()).unwrap(),
            cart_id, // Será definido no repository
            sku_id: Uuid::parse_str(domain.props().sku_id.value()).unwrap(),
            product_id: Uuid::parse_str(domain.props().product_id.value()).unwrap(),
            quantity: domain.props().quantity.try_into().unwrap(),
            unit_price_cents: domain.props().unit_price_cents,
            created_at: domain.props().created_at,
            updated_at: domain.props().updated_at,
        }
    }

    pub fn to_domain(persistence: CartItemSchema) -> CartItem {
        let props = CartItemProps {
            sku_id: UniqueEntityId::new(Some(persistence.sku_id.to_string())),
            product_id: UniqueEntityId::new(Some(persistence.product_id.to_string())),
            quantity: persistence.quantity.try_into().unwrap(),
            unit_price_cents: persistence.unit_price_cents,
            created_at: persistence.created_at,
            updated_at: persistence.updated_at,
        };

        let id = UniqueEntityId::new(Some(persistence.id.to_string()));
        CartItem::create(props, Some(id))
    }
}
