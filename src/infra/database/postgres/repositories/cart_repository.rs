use std::future::Future;

use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{
    core::{errors::AppError, unique_entity_id::UniqueEntityId},
    domain::shopping_cart::{
        application::repositories::cart_repository::CartRepository,
        enterprise::entities::cart::Cart,
    },
    infra::database::postgres::{
        mappers::cart_item_mapper::CartItemMapper, mappers::cart_mapper::CartMapper,
        schemas::cart_item_schema::CartItemSchema, schemas::cart_schema::CartSchema,
    },
};

pub struct PgCartRepository {
    pool: PgPool,
}

impl PgCartRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl CartRepository for PgCartRepository {
    fn get(
        &self,
        cart_id: UniqueEntityId,
    ) -> impl Future<Output = Result<Option<Cart>, AppError>> + Send {
        let pool = self.pool.clone();
        async move {
            let cart_id = Uuid::parse_str(cart_id.value())
                .map_err(|err| AppError::Persistence(err.to_string()))?;

            let cart_schema = sqlx::query_as::<_, CartSchema>(
                "SELECT id, user_id, status, currency, created_at, updated_at FROM carts WHERE id = $1",
            )
            .bind(cart_id)
            .fetch_optional(&pool)
            .await
            .map_err(|err| AppError::Persistence(err.to_string()))?;

            if let Some(cart_schema) = cart_schema {
                let items = sqlx::query_as::<_, CartItemSchema>(
                    "SELECT id, cart_id, sku_id, product_id, quantity, unit_price_cents, created_at, updated_at FROM cart_items WHERE cart_id = $1",
                )
                .bind(cart_id)
                .fetch_all(&pool)
                .await
                .map_err(|err| AppError::Persistence(err.to_string()))?
                .into_iter()
                .map(CartItemMapper::to_domain)
                .collect();

                Ok(Some(CartMapper::to_domain(cart_schema, items)))
            } else {
                Ok(None)
            }
        }
    }

    fn save(&self, cart: Cart) -> impl Future<Output = Result<(), AppError>> + Send {
        let pool = self.pool.clone();
        async move {
            let cart_schema = CartMapper::to_persistence(&cart);
            let mut tx = pool
                .begin()
                .await
                .map_err(|err| AppError::Persistence(err.to_string()))?;

            // Persist cart aggregate root
            sqlx::query(
                "INSERT INTO carts (id, user_id, status, currency, created_at, updated_at)
                 VALUES ($1, $2, $3, $4, $5, $6)
                 ON CONFLICT (id) DO UPDATE SET
                     user_id = EXCLUDED.user_id,
                     status = EXCLUDED.status,
                     currency = EXCLUDED.currency,
                     updated_at = EXCLUDED.updated_at",
            )
            .bind(cart_schema.id)
            .bind(cart_schema.user_id)
            .bind(cart_schema.status)
            .bind(cart_schema.currency)
            .bind(cart_schema.created_at)
            .bind(cart_schema.updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|err| AppError::Persistence(err.to_string()))?;

            // Fetch existing cart items from database
            let existing_item_ids: Vec<Uuid> =
                sqlx::query("SELECT id FROM cart_items WHERE cart_id = $1")
                    .bind(cart_schema.id)
                    .map(|row| row.try_get::<Uuid, _>("id").unwrap())
                    .fetch_all(&mut *tx)
                    .await
                    .map_err(|err| AppError::Persistence(err.to_string()))?;

            // Extract current item IDs from the cart entity
            let current_item_ids: Vec<Uuid> = cart
                .props()
                .items
                .iter()
                .map(|item| Uuid::parse_str(item.id().value()).unwrap())
                .collect();

            // Remove orphan items (items that exist in DB but not in the entity)
            for remove_id in existing_item_ids
                .into_iter()
                .filter(|id| !current_item_ids.contains(id))
            {
                sqlx::query("DELETE FROM cart_items WHERE id = $1")
                    .bind(remove_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(|err| AppError::Persistence(err.to_string()))?;
            }

            // Upsert all current cart items
            for item in cart.props().items.iter() {
                let item_schema = CartItemMapper::to_persistence(item, cart_schema.id);

                sqlx::query(
                    "INSERT INTO cart_items (id, cart_id, sku_id, product_id, quantity, unit_price_cents, created_at, updated_at)
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                     ON CONFLICT (id) DO UPDATE SET
                         cart_id = EXCLUDED.cart_id,
                         sku_id = EXCLUDED.sku_id,
                         product_id = EXCLUDED.product_id,
                         quantity = EXCLUDED.quantity,
                         unit_price_cents = EXCLUDED.unit_price_cents,
                         updated_at = EXCLUDED.updated_at",
                )
                .bind(item_schema.id)
                .bind(item_schema.cart_id)
                .bind(item_schema.sku_id)
                .bind(item_schema.product_id)
                .bind(item_schema.quantity)
                .bind(item_schema.unit_price_cents)
                .bind(item_schema.created_at)
                .bind(item_schema.updated_at)
                .execute(&mut *tx)
                .await
                .map_err(|err| AppError::Persistence(err.to_string()))?;
            }

            // Commit transaction (automatic rollback on error)
            tx.commit()
                .await
                .map_err(|err| AppError::Persistence(err.to_string()))?;

            Ok(())
        }
    }

    fn delete(
        &self,
        cart_id: UniqueEntityId,
    ) -> impl Future<Output = Result<bool, AppError>> + Send {
        let pool = self.pool.clone();
        async move {
            let id = Uuid::parse_str(cart_id.value())
                .map_err(|err| AppError::Persistence(err.to_string()))?;

            let result = sqlx::query("DELETE FROM carts WHERE id = $1")
                .bind(id)
                .execute(&pool)
                .await
                .map_err(|err| AppError::Persistence(err.to_string()))?;

            Ok(result.rows_affected() > 0)
        }
    }
}
