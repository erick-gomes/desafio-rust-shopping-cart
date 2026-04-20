use crate::core::unique_entity_id::UniqueEntityId;
use crate::domain::shopping_cart::enterprise::entities::cart::{Cart, CartProps, CartStatus};
use crate::domain::shopping_cart::enterprise::entities::cart_item::CartItem;
use crate::infra::database::postgres::schemas::cart_schema::CartSchema;
use uuid::Uuid;

pub struct CartMapper;

impl CartMapper {
    pub fn to_persistence(domain: &Cart) -> CartSchema {
        CartSchema {
            id: Uuid::parse_str(domain.id().value()).unwrap(),
            user_id: domain
                .props()
                .user_id
                .as_ref()
                .map(|id| Uuid::parse_str(id.value()).unwrap()),
            status: domain.props().status.value().to_string(),
            currency: domain.props().currency.clone(),
            created_at: domain.props().created_at,
            updated_at: domain.props().updated_at,
        }
    }

    pub fn to_domain(persistence: CartSchema, items: Vec<CartItem>) -> Cart {
        let status = match persistence.status.as_str() {
            "active" => CartStatus::Active,
            "abandoned" => CartStatus::Abandoned,
            "converted" => CartStatus::Converted,
            "merged" => CartStatus::Merged,
            _ => panic!("Invalid status"),
        };

        let props = CartProps {
            user_id: persistence
                .user_id
                .map(|id| UniqueEntityId::new(Some(id.to_string()))),
            status,
            currency: persistence.currency,
            items,
            created_at: persistence.created_at,
            updated_at: persistence.updated_at,
        };

        let id = UniqueEntityId::new(Some(persistence.id.to_string()));
        Cart::create(props, Some(id))
    }
}
