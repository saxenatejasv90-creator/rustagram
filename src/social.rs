use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;
use sqlx::FromRow;
use std::collections::HashMap;

use crate::auth::{AuthUser, MaybeUser};
use crate::error::{AppError, AppResult};
use crate::models::{NotificationItem, PostItem, StoryGroup, StoryItem};
use crate::state::AppState;

#[derive(Debug, FromRow)]
struct ReelRow {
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

#[derive(Debug, FromRow)]
struct StoryRow {
    id: i64,
    user_id: i64,
    username: String,
    avatar_url: String,
    media_url: String,
    created_at: String,
    expires_at: String,
    viewed: i64,
}

#[derive(Debug, Deserialize, Default)]
pub struct MarkReadRequest {
    pub ids: Option<Vec<i64>>,
}

pub async fn get_reels(
    State(state): State<AppState>,
    MaybeUser(viewer): MaybeUser,
) -> AppResult<Json<serde_json::Value>> {
    let viewer_id = viewer.as_ref().map(|u| u.id).unwrap_or(-1);
    let rows = sqlx::query_as::<_, ReelRow>(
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
        ORDER BY p.is_reel DESC, p.created_at DESC, p.id DESC
        LIMIT 30
        "#,
    )
    .bind(viewer_id)
    .bind(viewer_id)
    .fetch_all(&state.pool)
    .await?;

    let reels: Vec<PostItem> = rows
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

    Ok(Json(json!({ "reels": reels })))
}

pub async fn get_stories(
    State(state): State<AppState>,
    MaybeUser(viewer): MaybeUser,
) -> AppResult<Json<serde_json::Value>> {
    let viewer_id = viewer.as_ref().map(|u| u.id).unwrap_or(-1);
    let now = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();

    let rows = sqlx::query_as::<_, StoryRow>(
        r#"
        SELECT
            s.id,
            s.user_id,
            u.username,
            u.avatar_url,
            s.media_url,
            s.created_at,
            s.expires_at,
            EXISTS(SELECT 1 FROM story_views sv WHERE sv.story_id = s.id AND sv.user_id = ?) AS viewed
        FROM stories s
        JOIN users u ON u.id = s.user_id
        WHERE s.expires_at > ?
        ORDER BY s.created_at DESC, s.id DESC
        "#,
    )
    .bind(viewer_id)
    .bind(&now)
    .fetch_all(&state.pool)
    .await?;

    let mut order: Vec<i64> = Vec::new();
    let mut map: HashMap<i64, StoryGroup> = HashMap::new();
    for r in rows {
        let item = StoryItem {
            id: r.id,
            user_id: r.user_id,
            username: r.username.clone(),
            avatar_url: r.avatar_url.clone(),
            media_url: r.media_url,
            created_at: r.created_at,
            expires_at: r.expires_at,
            viewed: r.viewed != 0,
        };
        let entry = map.entry(r.user_id).or_insert_with(|| {
            order.push(r.user_id);
            StoryGroup {
                user_id: r.user_id,
                username: r.username,
                avatar_url: r.avatar_url,
                all_viewed: true,
                stories: Vec::new(),
            }
        });
        if !item.viewed {
            entry.all_viewed = false;
        }
        entry.stories.push(item);
    }

    let groups: Vec<StoryGroup> = order
        .into_iter()
        .filter_map(|uid| map.remove(&uid))
        .collect();

    Ok(Json(json!({ "story_groups": groups })))
}

pub async fn view_story(
    State(state): State<AppState>,
    user: AuthUser,
    Path(story_id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    let exists: Option<i64> = sqlx::query_scalar("SELECT id FROM stories WHERE id = ?")
        .bind(story_id)
        .fetch_optional(&state.pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("Story not found.".into()));
    }

    sqlx::query("INSERT OR IGNORE INTO story_views (story_id, user_id) VALUES (?, ?)")
        .bind(story_id)
        .bind(user.id)
        .execute(&state.pool)
        .await?;

    Ok(Json(json!({ "story_id": story_id, "viewed": true })))
}

pub async fn get_notifications(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let items = sqlx::query_as::<_, NotificationItem>(
        r#"
        SELECT
            n.id,
            n.actor_id,
            u.username AS actor_username,
            u.avatar_url AS actor_avatar_url,
            n.type,
            n.post_id,
            n.comment_id,
            c.body AS comment_preview,
            n.read_at,
            n.created_at
        FROM notifications n
        JOIN users u ON u.id = n.actor_id
        LEFT JOIN comments c ON c.id = n.comment_id
        WHERE n.user_id = ?
        ORDER BY n.created_at DESC, n.id DESC
        LIMIT 50
        "#,
    )
    .bind(user.id)
    .fetch_all(&state.pool)
    .await?;

    let unread_count = items.iter().filter(|n| n.read_at.is_none()).count();
    Ok(Json(json!({
        "notifications": items,
        "unread_count": unread_count
    })))
}

pub async fn mark_notifications_read(
    State(state): State<AppState>,
    user: AuthUser,
    body: Option<Json<MarkReadRequest>>,
) -> AppResult<Json<serde_json::Value>> {
    let now = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let ids = body.and_then(|b| b.0.ids).unwrap_or_default();

    let updated = if ids.is_empty() {
        sqlx::query("UPDATE notifications SET read_at = ? WHERE user_id = ? AND read_at IS NULL")
            .bind(&now)
            .bind(user.id)
            .execute(&state.pool)
            .await?
            .rows_affected()
    } else {
        let mut count = 0u64;
        for id in ids {
            let res = sqlx::query(
                "UPDATE notifications SET read_at = ? WHERE id = ? AND user_id = ? AND read_at IS NULL",
            )
            .bind(&now)
            .bind(id)
            .bind(user.id)
            .execute(&state.pool)
            .await?;
            count += res.rows_affected();
        }
        count
    };

    Ok(Json(json!({ "marked_read": updated, "unread_count": 0 })))
}
