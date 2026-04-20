use serde::Serialize;
use uuid::Uuid;

use crate::domain::shopping_cart::enterprise::entities::sku::Sku;

#[derive(Serialize)]
pub struct SkuPresenter {
    pub id: Uuid,
    pub product_id: Uuid,
    pub sku_code: String,
    pub color: String,
    pub size: String,
    pub stock_quantity: i32,
}

pub struct SkuPresenterMapper;

impl SkuPresenterMapper {
    pub fn to_http(sku: &Sku) -> SkuPresenter {
        SkuPresenter {
            id: Uuid::parse_str(sku.id().value()).unwrap(),
            product_id: Uuid::parse_str(sku.props().product_id.value()).unwrap(),
            sku_code: sku.props().sku_code.clone(),
            color: sku.props().color.clone(),
            size: sku.props().size.clone(),
            stock_quantity: sku.props().stock_quantity,
        }
    }
}
