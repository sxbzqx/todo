use config::AppConfig;
use database::init_pool;
use routes::setup_router;

mod config;
mod database;
mod errors;
mod handlers;
mod middleware;
mod models;
mod repositories;
mod routes;
mod services;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let config = AppConfig::load();

    tracing::info!("Connecting to database...");
    let pool = match init_pool(&config.database_url).await {
        Ok(pool) => pool,
        Err(e) => {
            tracing::error!("Failed to connect to database: {}", e);
            std::process::exit(1);
        }
    };
    tracing::info!("Connected to database");

    tracing::info!("Running migrations...");
    match sqlx::migrate!("./migrations").run(&pool).await {
        Ok(_) => tracing::info!("Migrations applied"),
        Err(e) => {
            tracing::error!("Failed to apply migrations: {}", e);
            std::process::exit(1);
        }
    }

    let repository = repositories::TaskRepository::new(pool);
    let service = services::TaskService::new(repository).shared();

    let app = setup_router(service);

    let addr = format!("0.0.0.0:{}", config.server_port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");

    tracing::info!("Server listening on http://{}", addr);

    axum::serve(listener, app)
        .await
        .expect("Server error");
}
