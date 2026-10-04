pub mod api;
pub mod bitcoin;
pub mod cache;
pub mod config;
pub mod db;
pub mod explorer;
pub mod providers;
pub mod security;
pub mod tools;
pub mod wallet_api;

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    pub cache: redis::aio::ConnectionManager,
    pub explorer: std::sync::Arc<explorer::Explorer>,
}
