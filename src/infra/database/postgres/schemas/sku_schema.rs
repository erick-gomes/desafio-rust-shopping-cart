use sqlx::FromRow;
use uuid::Uuid;

#[derive(FromRow)]
pub struct SkuSchema {
    pub id: Uuid,
    pub product_id: Uuid,
    pub sku_code: String,
    pub color: String,
    pub size: String,
    pub stock_quantity: i32,
}
