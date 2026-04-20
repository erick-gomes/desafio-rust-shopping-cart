use serde::Serialize;
use uuid::Uuid;

use crate::domain::shopping_cart::enterprise::entities::product::Product;

#[derive(Serialize)]
pub struct ProductPresenter {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub category: String,
}

pub struct ProductPresenterMapper;

impl ProductPresenterMapper {
    pub fn to_http(product: &Product) -> ProductPresenter {
        ProductPresenter {
            id: Uuid::parse_str(product.id().value()).unwrap(),
            name: product.props().name.clone(),
            description: product.props().description.clone(),
            category: product.props().category.clone(),
        }
    }
}
