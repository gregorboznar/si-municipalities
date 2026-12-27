use axum::{
    http::{HeaderValue, Method},
    routing::get,
    Router,
};
use std::net::SocketAddr;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use si_municipalities_backend::{db, routes};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,si_municipalities_backend=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/si_municipalities".into());
    let host = std::env::var("BACKEND_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port: u16 = std::env::var("BACKEND_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);
    let cors_origin =
        std::env::var("CORS_ORIGIN").unwrap_or_else(|_| "http://localhost:3000".into());

    tracing::info!("Povezovanje z bazo PostgreSQL...");
    let pool = db::create_pool(&database_url).await?;

    tracing::info!("Poganjam SQL migracije...");
    db::run_migrations(&pool).await?;

    let cors = CorsLayer::new()
        .allow_origin(cors_origin.parse::<HeaderValue>()?)
        .allow_methods([Method::GET, Method::OPTIONS])
        .allow_headers(tower_http::cors::Any);

    let app = Router::new()
        .route("/health", get(routes::health))
        .route("/api/municipalities", get(routes::list_municipalities))
        .route(
            "/api/municipalities/:slug",
            get(routes::get_municipality_by_slug),
        )
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(pool);

    let addr: SocketAddr = format!("{host}:{port}").parse()?;
    tracing::info!("si-municipalities API posluša na http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
