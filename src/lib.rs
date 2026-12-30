use axum::extract::DefaultBodyLimit;
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use serde_json::json;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

pub mod auth;
pub mod db;
pub mod error;
pub mod models;
pub mod posts;
pub mod seed;
pub mod social;
pub mod state;
pub mod users;
pub mod video;
pub mod views;

use state::AppState;

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok", "service": "rustagram" }))
}

pub fn build_app(state: AppState) -> Router {
    let static_dir = state.static_dir.clone();
    let body_limit = state.max_upload_bytes.saturating_add(1024 * 1024);

    Router::new()
        // HTML Pages
        .route("/", get(views::home_page))
        .route("/reels", get(views::reels_page))
        .route("/explore", get(views::explore_page))
        .route("/upload", get(views::upload_page))
        .route("/notifications", get(views::notifications_page))
        .route("/login", get(views::login_page))
        .route("/signup", get(views::signup_page))
        .route("/u/:username", get(views::profile_page))
        .route("/posts/:id", get(views::post_page))
        // Health
        .route("/api/health", get(health))
        // Auth API
        .route("/api/auth/signup", post(auth::signup))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/me", get(auth::me))
        .route("/api/me", patch(auth::update_me))
        // Feed & Posts API
        .route("/api/feed", get(posts::get_feed))
        .route("/api/posts", post(posts::create_post))
        .route("/api/posts/:id", get(posts::get_post_by_id))
        .route("/api/posts/:id/like", post(posts::like_post))
        .route("/api/posts/:id/like", delete(posts::unlike_post))
        .route("/api/posts/:id/comments", get(posts::get_comments))
        .route("/api/posts/:id/comments", post(posts::add_comment))
        // Users, Follows, Search, Explore API
        .route("/api/users/:username", get(users::get_profile))
        .route("/api/users/:username/follow", post(users::follow_user))
        .route("/api/users/:username/follow", delete(users::unfollow_user))
        .route("/api/search", get(users::search_users))
        .route("/api/explore", get(users::explore))
        // Reels, Stories, Notifications API
        .route("/api/reels", get(social::get_reels))
        .route("/api/stories", get(social::get_stories))
        .route("/api/stories/:id/view", post(social::view_story))
        .route("/api/notifications", get(social::get_notifications))
        .route(
            "/api/notifications/read",
            post(social::mark_notifications_read),
        )
        // Video streaming with HTTP Byte Range support
        .route("/static/videos/*path", get(video::serve_video))
        .nest_service("/static", ServeDir::new(static_dir))
        .layer(DefaultBodyLimit::max(body_limit))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
