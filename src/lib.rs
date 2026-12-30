use std::path::Path;

use crate::error::AppError;

pub mod db;
pub mod error;
pub mod state;
pub mod video;

pub async fn build_base_state(
    database_url: &str,
    static_dir: impl AsRef<Path>,
) -> Result<state::AppState, AppError> {
    let pool = db::connect_and_migrate(database_url).await?;
    let static_path = static_dir.as_ref().to_path_buf();
    tokio::fs::create_dir_all(static_path.join("videos").join("uploads")).await?;
    Ok(state::AppState::new(
        pool,
        static_path,
        false,
        168,
        25 * 1024 * 1024,
    ))
}
