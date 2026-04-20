use std::future::Future;

use crate::{
    core::{errors::AppError, unique_entity_id::UniqueEntityId},
    domain::shopping_cart::{
        application::repositories::product_repository::ProductRepository,
        enterprise::entities::product::Product,
    },
    infra::database::postgres::{
        mappers::product_mapper::ProductMapper, schemas::product_schema::ProductSchema,
    },
};
use sqlx::PgPool;
use uuid::Uuid;

pub struct PgProductRepository {
    pool: PgPool,
}

impl PgProductRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl ProductRepository for PgProductRepository {
    fn find_by_sku(
        &self,
        sku_id: UniqueEntityId,
    ) -> impl Future<Output = Result<Option<Product>, AppError>> + Send {
        let pool = self.pool.clone();
        async move {
            let sku_id = Uuid::parse_str(sku_id.value())
                .map_err(|err| AppError::Persistence(err.to_string()))?;

            let product = sqlx::query_as::<_, ProductSchema>(
                "SELECT p.id, p.name, p.description, p.category
                 FROM products p
                 INNER JOIN skus s ON s.product_id = p.id
                 WHERE s.id = $1",
            )
            .bind(sku_id)
            .fetch_optional(&pool)
            .await
            .map_err(|err| AppError::Persistence(err.to_string()))?;

            Ok(product.map(ProductMapper::to_domain))
        }
    }
}
