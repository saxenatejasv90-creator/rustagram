use std::net::SocketAddr;
use std::path::PathBuf;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use rustagram::state::AppState;
use rustagram::{build_app, db, seed};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rustagram=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://rustagram.db?mode=rwc".into());
    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let cookie_secure = std::env::var("COOKIE_SECURE")
        .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE"))
        .unwrap_or(false);
    let session_ttl_hours: i64 = std::env::var("SESSION_TTL_HOURS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(168);
    let max_upload_bytes: usize = std::env::var("MAX_UPLOAD_BYTES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(25 * 1024 * 1024);
    let auto_seed = std::env::var("AUTO_SEED")
        .map(|v| !matches!(v.as_str(), "0" | "false" | "FALSE"))
        .unwrap_or(true);

    let pool = db::connect_and_migrate(&database_url).await?;
    if auto_seed {
        let _ = seed::seed_demo_data(&pool).await?;
    }

    let static_dir = PathBuf::from("static");
    tokio::fs::create_dir_all(static_dir.join("videos").join("uploads")).await?;

    let state = AppState::new(
        pool,
        static_dir,
        cookie_secure,
        session_ttl_hours,
        max_upload_bytes,
    );

    let app = build_app(state);
    let addr: SocketAddr = bind_addr.parse()?;
    tracing::info!("Rustagram listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
