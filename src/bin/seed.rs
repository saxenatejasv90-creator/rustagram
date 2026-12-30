use rustagram::db;
use rustagram::seed;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rustagram=info".into()),
        )
        .init();

    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://rustagram.db?mode=rwc".into());
    let pool = db::connect_and_migrate(&database_url).await?;
    let seeded = seed::seed_demo_data(&pool).await?;
    if seeded {
        println!("Demo data seeded successfully. Login with alice / password123 (or bob, carol).");
    } else {
        println!("Database already contains users; nothing new seeded.");
    }
    Ok(())
}
