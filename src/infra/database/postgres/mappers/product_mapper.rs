use crate::core::unique_entity_id::UniqueEntityId;
use crate::domain::shopping_cart::enterprise::entities::product::{Product, ProductProps};
use crate::infra::database::postgres::schemas::product_schema::ProductSchema;
use uuid::Uuid;
pub struct ProductMapper;

impl ProductMapper {
    pub fn to_domain(product_schema: ProductSchema) -> Product {
        let props = ProductProps {
            name: product_schema.name,
            description: product_schema.description,
            category: product_schema.category,
        };

        Product::create(
            props,
            Some(UniqueEntityId::new(Some(product_schema.id.to_string()))),
        )
    }

    pub fn to_persistence(domain: &Product) -> ProductSchema {
        ProductSchema {
            id: Uuid::parse_str(domain.id().value()).unwrap(),
            name: domain.props().name.clone(),
            description: domain.props().description.clone(),
            category: domain.props().category.clone(),
        }
    }
}
