use axum::Router;
use desafio_rust_shopping_cart::domain::shopping_cart::application::services::cart_service::CartService;
use desafio_rust_shopping_cart::infra::database::postgres::repositories::cart_repository::PgCartRepository;
use desafio_rust_shopping_cart::infra::database::postgres::repositories::product_repository::PgProductRepository;
use desafio_rust_shopping_cart::infra::http::routes::cart_routes;
use sqlx::PgPool;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL")?;
    let pool = PgPool::connect(&database_url).await?;

    // Injeção de Dependência
    let cart_repo = PgCartRepository::new(pool.clone());
    let product_repo = PgProductRepository::new(pool.clone());
    let cart_service = Arc::new(CartService::new(cart_repo, product_repo));

    // Rotas aninhadas conforme struct.md
    let app = Router::new().nest("/cart", cart_routes::cart_routes(cart_service));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("🚀 Servidor rodando em http://localhost:3000");
    axum::serve(listener, app).await?;

    Ok(())
}
