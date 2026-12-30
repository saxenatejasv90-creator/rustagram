use axum::extract::{Path, Query, State};
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use sqlx::FromRow;

use crate::auth::{AuthUser, MaybeUser};
use crate::error::{AppError, AppResult};
use crate::models::{PostItem, ProfileResponse, UserPublic, UserSearchResult};
use crate::posts::fetch_user_posts;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    #[serde(default)]
    pub q: String,
}

#[derive(Debug, FromRow)]
struct UserSearchRow {
    id: i64,
    username: String,
    bio: String,
    avatar_url: String,
    followers_count: i64,
    is_following: i64,
}

#[derive(Debug, FromRow)]
struct ExplorePostRow {
    id: i64,
    user_id: i64,
    username: String,
    avatar_url: String,
    caption: String,
    video_url: String,
    is_reel: i64,
    created_at: String,
    likes_count: i64,
    comments_count: i64,
    liked_by_me: i64,
    followed_by_me: i64,
}

pub async fn get_profile(
    State(state): State<AppState>,
    MaybeUser(viewer): MaybeUser,
    Path(username): Path<String>,
) -> AppResult<Json<ProfileResponse>> {
    let viewer_id = viewer.as_ref().map(|u| u.id).unwrap_or(-1);
    let user = sqlx::query_as::<_, UserPublic>(
        "SELECT id, username, bio, avatar_url, created_at FROM users WHERE LOWER(username) = ?",
    )
    .bind(username.trim().to_lowercase())
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found.".into()))?;

    let followers_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM follows WHERE following_id = ?")
            .bind(user.id)
            .fetch_one(&state.pool)
            .await?;
    let following_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM follows WHERE follower_id = ?")
            .bind(user.id)
            .fetch_one(&state.pool)
            .await?;
    let is_following_i: i64 = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM follows WHERE follower_id = ? AND following_id = ?)",
    )
    .bind(viewer_id)
    .bind(user.id)
    .fetch_one(&state.pool)
    .await?;

    let posts = fetch_user_posts(&state, user.id, viewer_id).await?;
    let posts_count = posts.len() as i64;
    let is_self = viewer_id == user.id;

    Ok(Json(ProfileResponse {
        user,
        followers_count,
        following_count,
        posts_count,
        is_following: is_following_i != 0,
        is_self,
        posts,
    }))
}

pub async fn follow_user(
    State(state): State<AppState>,
    user: AuthUser,
    Path(username): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let target_id: Option<i64> =
        sqlx::query_scalar("SELECT id FROM users WHERE LOWER(username) = ?")
            .bind(username.trim().to_lowercase())
            .fetch_optional(&state.pool)
            .await?;
    let Some(target_id) = target_id else {
        return Err(AppError::NotFound("User not found.".into()));
    };
    if target_id == user.id {
        return Err(AppError::BadRequest("You cannot follow yourself.".into()));
    }

    let inserted =
        sqlx::query("INSERT OR IGNORE INTO follows (follower_id, following_id) VALUES (?, ?)")
            .bind(user.id)
            .bind(target_id)
            .execute(&state.pool)
            .await?;

    if inserted.rows_affected() > 0 {
        sqlx::query(
            "INSERT INTO notifications (user_id, actor_id, type, post_id, comment_id) VALUES (?, ?, 'follow', NULL, NULL)",
        )
        .bind(target_id)
        .bind(user.id)
        .execute(&state.pool)
        .await?;
    }

    let followers_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM follows WHERE following_id = ?")
            .bind(target_id)
            .fetch_one(&state.pool)
            .await?;

    Ok(Json(json!({
        "following": true,
        "followers_count": followers_count
    })))
}

pub async fn unfollow_user(
    State(state): State<AppState>,
    user: AuthUser,
    Path(username): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let target_id: Option<i64> =
        sqlx::query_scalar("SELECT id FROM users WHERE LOWER(username) = ?")
            .bind(username.trim().to_lowercase())
            .fetch_optional(&state.pool)
            .await?;
    let Some(target_id) = target_id else {
        return Err(AppError::NotFound("User not found.".into()));
    };

    sqlx::query("DELETE FROM follows WHERE follower_id = ? AND following_id = ?")
        .bind(user.id)
        .bind(target_id)
        .execute(&state.pool)
        .await?;

    let followers_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM follows WHERE following_id = ?")
            .bind(target_id)
            .fetch_one(&state.pool)
            .await?;

    Ok(Json(json!({
        "following": false,
        "followers_count": followers_count
    })))
}

pub async fn search_users(
    State(state): State<AppState>,
    MaybeUser(viewer): MaybeUser,
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<serde_json::Value>> {
    let viewer_id = viewer.as_ref().map(|u| u.id).unwrap_or(-1);
    let q = query.q.trim().to_lowercase();
    let pattern = format!("%{q}%");

    let rows = sqlx::query_as::<_, UserSearchRow>(
        r#"
        SELECT
            u.id,
            u.username,
            u.bio,
            u.avatar_url,
            (SELECT COUNT(*) FROM follows f WHERE f.following_id = u.id) AS followers_count,
            EXISTS(SELECT 1 FROM follows f WHERE f.follower_id = ? AND f.following_id = u.id) AS is_following
        FROM users u
        WHERE (? = '' OR LOWER(u.username) LIKE ? OR LOWER(u.bio) LIKE ?)
        ORDER BY followers_count DESC, u.username ASC
        LIMIT 20
        "#,
    )
    .bind(viewer_id)
    .bind(&q)
    .bind(&pattern)
    .bind(&pattern)
    .fetch_all(&state.pool)
    .await?;

    let users: Vec<UserSearchResult> = rows
        .into_iter()
        .map(|r| UserSearchResult {
            id: r.id,
            username: r.username,
            bio: r.bio,
            avatar_url: r.avatar_url,
            followers_count: r.followers_count,
            is_following: r.is_following != 0,
        })
        .collect();

    Ok(Json(json!({ "query": q, "users": users })))
}

pub async fn explore(
    State(state): State<AppState>,
    MaybeUser(viewer): MaybeUser,
) -> AppResult<Json<serde_json::Value>> {
    let viewer_id = viewer.as_ref().map(|u| u.id).unwrap_or(-1);

    let post_rows = sqlx::query_as::<_, ExplorePostRow>(
        r#"
        SELECT
            p.id,
            p.user_id,
            u.username,
            u.avatar_url,
            p.caption,
            p.video_url,
            p.is_reel,
            p.created_at,
            (SELECT COUNT(*) FROM likes l WHERE l.post_id = p.id) AS likes_count,
            (SELECT COUNT(*) FROM comments c WHERE c.post_id = p.id) AS comments_count,
            EXISTS(SELECT 1 FROM likes l WHERE l.post_id = p.id AND l.user_id = ?) AS liked_by_me,
            EXISTS(SELECT 1 FROM follows f WHERE f.follower_id = ? AND f.following_id = p.user_id) AS followed_by_me
        FROM posts p
        JOIN users u ON u.id = p.user_id
        ORDER BY likes_count DESC, comments_count DESC, p.created_at DESC
        LIMIT 30
        "#,
    )
    .bind(viewer_id)
    .bind(viewer_id)
    .fetch_all(&state.pool)
    .await?;

    let posts: Vec<PostItem> = post_rows
        .into_iter()
        .map(|r| PostItem {
            id: r.id,
            user_id: r.user_id,
            username: r.username,
            avatar_url: r.avatar_url,
            caption: r.caption,
            video_url: r.video_url,
            is_reel: r.is_reel != 0,
            created_at: r.created_at,
            likes_count: r.likes_count,
            comments_count: r.comments_count,
            liked_by_me: r.liked_by_me != 0,
            followed_by_me: r.followed_by_me != 0,
        })
        .collect();

    let user_rows = sqlx::query_as::<_, UserSearchRow>(
        r#"
        SELECT
            u.id,
            u.username,
            u.bio,
            u.avatar_url,
            (SELECT COUNT(*) FROM follows f WHERE f.following_id = u.id) AS followers_count,
            EXISTS(SELECT 1 FROM follows f WHERE f.follower_id = ? AND f.following_id = u.id) AS is_following
        FROM users u
        WHERE u.id != ?
        ORDER BY followers_count DESC, u.username ASC
        LIMIT 8
        "#,
    )
    .bind(viewer_id)
    .bind(viewer_id)
    .fetch_all(&state.pool)
    .await?;

    let suggested_users: Vec<UserSearchResult> = user_rows
        .into_iter()
        .map(|r| UserSearchResult {
            id: r.id,
            username: r.username,
            bio: r.bio,
            avatar_url: r.avatar_url,
            followers_count: r.followers_count,
            is_following: r.is_following != 0,
        })
        .collect();

    Ok(Json(json!({
        "posts": posts,
        "suggested_users": suggested_users
    })))
}
