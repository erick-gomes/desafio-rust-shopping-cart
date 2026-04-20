use sqlx::FromRow;
use uuid::Uuid;

#[derive(FromRow)]
pub struct ProductSchema {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub category: String,
}
