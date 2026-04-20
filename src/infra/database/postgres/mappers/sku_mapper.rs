use crate::core::unique_entity_id::UniqueEntityId;
use crate::domain::shopping_cart::enterprise::entities::sku::{Sku, SkuProps};
use crate::infra::database::postgres::schemas::sku_schema::SkuSchema;

pub struct SkuMapper;

impl SkuMapper {
    pub fn to_domain(persistence: SkuSchema) -> Sku {
        let props = SkuProps {
            product_id: UniqueEntityId::new(Some(persistence.product_id.to_string())),
            sku_code: persistence.sku_code,
            color: persistence.color,
            size: persistence.size,
            stock_quantity: persistence.stock_quantity,
        };

        let id = UniqueEntityId::new(Some(persistence.id.to_string()));
        Sku::create(props, Some(id))
    }

    pub fn to_persistence(domain: &Sku) -> SkuSchema {
        SkuSchema {
            id: uuid::Uuid::parse_str(domain.id().value()).unwrap(),
            product_id: uuid::Uuid::parse_str(domain.props().product_id.value()).unwrap(),
            sku_code: domain.props().sku_code.clone(),
            color: domain.props().color.clone(),
            size: domain.props().size.clone(),
            stock_quantity: domain.props().stock_quantity,
        }
    }
}
