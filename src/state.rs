use sqlx::SqlitePool;
use std::path::PathBuf;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub static_dir: PathBuf,
    pub uploads_dir: PathBuf,
    pub cookie_secure: bool,
    pub session_ttl_hours: i64,
    pub max_upload_bytes: usize,
}

impl AppState {
    pub fn new(
        pool: SqlitePool,
        static_dir: PathBuf,
        cookie_secure: bool,
        session_ttl_hours: i64,
        max_upload_bytes: usize,
    ) -> Self {
        let uploads_dir = static_dir.join("videos").join("uploads");
        Self {
            pool,
            static_dir,
            uploads_dir,
            cookie_secure,
            session_ttl_hours,
            max_upload_bytes,
        }
    }
}
