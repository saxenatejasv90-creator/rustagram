use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use sqlx::FromRow;
use uuid::Uuid;

use crate::auth::{AuthUser, MaybeUser};
use crate::error::{AppError, AppResult};
use crate::models::{CommentItem, PostItem};
use crate::state::AppState;

#[derive(Debug, FromRow)]
struct PostRow {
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

impl From<PostRow> for PostItem {
    fn from(r: PostRow) -> Self {
        Self {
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
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct FeedQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCommentRequest {
    pub body: String,
}

#[derive(Debug, Deserialize)]
struct CreatePostJson {
    pub caption: Option<String>,
    pub video_url: String,
    #[serde(default)]
    pub is_reel: bool,
}

pub async fn get_feed(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
    Query(query): Query<FeedQuery>,
) -> AppResult<Json<serde_json::Value>> {
    let viewer_id = user.as_ref().map(|u| u.id).unwrap_or(-1);
    let limit = query.limit.unwrap_or(20).clamp(1, 50);
    let offset = query.offset.unwrap_or(0).max(0);

    // Home feed prioritizes followed users + own posts first, then suggested posts.
    let rows = sqlx::query_as::<_, PostRow>(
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
        ORDER BY
            CASE
                WHEN p.user_id = ? THEN 0
                WHEN EXISTS(SELECT 1 FROM follows f WHERE f.follower_id = ? AND f.following_id = p.user_id) THEN 0
                ELSE 1
            END ASC,
            p.created_at DESC,
            p.id DESC
        LIMIT ? OFFSET ?
        "#,
    )
    .bind(viewer_id)
    .bind(viewer_id)
    .bind(viewer_id)
    .bind(viewer_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    let items: Vec<PostItem> = rows.into_iter().map(Into::into).collect();
    Ok(Json(json!({ "posts": items })))
}

pub async fn get_post_by_id(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
    Path(post_id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    let viewer_id = user.as_ref().map(|u| u.id).unwrap_or(-1);
    let post = fetch_single_post(&state, post_id, viewer_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Post not found.".into()))?;
    let comments = fetch_comments(&state, post_id).await?;
    Ok(Json(json!({ "post": post, "comments": comments })))
}

pub async fn fetch_single_post(
    state: &AppState,
    post_id: i64,
    viewer_id: i64,
) -> AppResult<Option<PostItem>> {
    let row = sqlx::query_as::<_, PostRow>(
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
        WHERE p.id = ?
        "#,
    )
    .bind(viewer_id)
    .bind(viewer_id)
    .bind(post_id)
    .fetch_optional(&state.pool)
    .await?;

    Ok(row.map(Into::into))
}

pub async fn fetch_user_posts(
    state: &AppState,
    target_user_id: i64,
    viewer_id: i64,
) -> AppResult<Vec<PostItem>> {
    let rows = sqlx::query_as::<_, PostRow>(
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
        WHERE p.user_id = ?
        ORDER BY p.created_at DESC, p.id DESC
        "#,
    )
    .bind(viewer_id)
    .bind(viewer_id)
    .bind(target_user_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn create_post(
    State(state): State<AppState>,
    user: AuthUser,
    headers: HeaderMap,
    request: axum::extract::Request,
) -> AppResult<impl IntoResponse> {
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_lowercase();

    let (caption, video_url, is_reel) = if content_type.starts_with("multipart/form-data") {
        use axum::extract::FromRequest;
        let mut multipart = Multipart::from_request(request, &state)
            .await
            .map_err(|e| AppError::BadRequest(format!("Invalid multipart form: {e}")))?;

        let mut caption = String::new();
        let mut is_reel = false;
        let mut saved_video_url: Option<String> = None;

        while let Some(field) = multipart
            .next_field()
            .await
            .map_err(|e| AppError::BadRequest(format!("Error reading upload field: {e}")))?
        {
            let name = field.name().unwrap_or("").to_string();
            match name.as_str() {
                "caption" => {
                    caption = field
                        .text()
                        .await
                        .map_err(|e| AppError::BadRequest(format!("Invalid caption: {e}")))?
                        .trim()
                        .chars()
                        .take(500)
                        .collect();
                }
                "is_reel" => {
                    let val = field.text().await.unwrap_or_default();
                    is_reel = matches!(val.as_str(), "1" | "true" | "on" | "yes");
                }
                "video" => {
                    let filename = field.file_name().unwrap_or("upload.mp4").to_lowercase();
                    let mime = field.content_type().unwrap_or("").to_lowercase();
                    let ext = validate_video_file(&filename, &mime)?;

                    let mut bytes = Vec::new();
                    let mut field = field;
                    while let Some(chunk) = field
                        .chunk()
                        .await
                        .map_err(|e| AppError::BadRequest(format!("Upload stream error: {e}")))?
                    {
                        if bytes.len() + chunk.len() > state.max_upload_bytes {
                            return Err(AppError::PayloadTooLarge(format!(
                                "Video exceeds maximum size of {} MB.",
                                state.max_upload_bytes / (1024 * 1024)
                            )));
                        }
                        bytes.extend_from_slice(&chunk);
                    }
                    if bytes.is_empty() {
                        return Err(AppError::BadRequest("Uploaded video file is empty.".into()));
                    }

                    tokio::fs::create_dir_all(&state.uploads_dir).await?;
                    let out_name = format!("{}.{ext}", Uuid::new_v4());
                    let out_path = state.uploads_dir.join(&out_name);
                    tokio::fs::write(&out_path, &bytes).await?;
                    saved_video_url = Some(format!("/static/videos/uploads/{out_name}"));
                }
                _ => {}
            }
        }

        let video_url = saved_video_url
            .ok_or_else(|| AppError::BadRequest("Please select a video file to upload.".into()))?;
        (caption, video_url, is_reel)
    } else {
        let bytes = axum::body::to_bytes(request.into_body(), 1024 * 64)
            .await
            .map_err(|e| AppError::BadRequest(format!("Invalid request body: {e}")))?;
        let payload: CreatePostJson = serde_json::from_slice(&bytes)
            .map_err(|e| AppError::BadRequest(format!("Invalid JSON payload: {e}")))?;
        let trimmed = payload.video_url.trim();
        if !trimmed.starts_with("/static/videos/") || trimmed.contains("..") {
            return Err(AppError::BadRequest(
                "video_url must point to a local file under /static/videos/.".into(),
            ));
        }
        let caption = payload
            .caption
            .unwrap_or_default()
            .trim()
            .chars()
            .take(500)
            .collect();
        (caption, trimmed.to_string(), payload.is_reel)
    };

    let post_id: i64 = sqlx::query_scalar(
        "INSERT INTO posts (user_id, caption, video_url, is_reel) VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind(user.id)
    .bind(&caption)
    .bind(&video_url)
    .bind(if is_reel { 1 } else { 0 })
    .fetch_one(&state.pool)
    .await?;

    let post = fetch_single_post(&state, post_id, user.id)
        .await?
        .ok_or_else(|| AppError::Internal("failed to fetch created post".into()))?;
    Ok((StatusCode::CREATED, Json(json!({ "post": post }))))
}

fn validate_video_file(filename: &str, mime: &str) -> AppResult<&'static str> {
    let ext = std::path::Path::new(filename)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    let safe_ext = match ext.as_str() {
        "mp4" | "m4v" => "mp4",
        "webm" => "webm",
        "mov" => "mov",
        _ => match mime {
            "video/mp4" => "mp4",
            "video/webm" => "webm",
            "video/quicktime" => "mov",
            _ => {
                return Err(AppError::BadRequest(
                    "Only MP4, WebM, and MOV video files are supported.".into(),
                ));
            }
        },
    };

    if !mime.is_empty() && !mime.starts_with("video/") && mime != "application/octet-stream" {
        return Err(AppError::BadRequest(
            "Invalid content type; please upload a video file.".into(),
        ));
    }

    Ok(safe_ext)
}

pub async fn like_post(
    State(state): State<AppState>,
    user: AuthUser,
    Path(post_id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    let owner_id: Option<i64> = sqlx::query_scalar("SELECT user_id FROM posts WHERE id = ?")
        .bind(post_id)
        .fetch_optional(&state.pool)
        .await?;
    let Some(owner_id) = owner_id else {
        return Err(AppError::NotFound("Post not found.".into()));
    };

    let inserted = sqlx::query("INSERT OR IGNORE INTO likes (user_id, post_id) VALUES (?, ?)")
        .bind(user.id)
        .bind(post_id)
        .execute(&state.pool)
        .await?;

    if inserted.rows_affected() > 0 && owner_id != user.id {
        sqlx::query(
            "INSERT INTO notifications (user_id, actor_id, type, post_id, comment_id) VALUES (?, ?, 'like', ?, NULL)",
        )
        .bind(owner_id)
        .bind(user.id)
        .bind(post_id)
        .execute(&state.pool)
        .await?;
    }

    let likes_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM likes WHERE post_id = ?")
        .bind(post_id)
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(json!({ "liked": true, "likes_count": likes_count })))
}

pub async fn unlike_post(
    State(state): State<AppState>,
    user: AuthUser,
    Path(post_id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    let exists: Option<i64> = sqlx::query_scalar("SELECT id FROM posts WHERE id = ?")
        .bind(post_id)
        .fetch_optional(&state.pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("Post not found.".into()));
    }

    sqlx::query("DELETE FROM likes WHERE user_id = ? AND post_id = ?")
        .bind(user.id)
        .bind(post_id)
        .execute(&state.pool)
        .await?;

    let likes_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM likes WHERE post_id = ?")
        .bind(post_id)
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(json!({ "liked": false, "likes_count": likes_count })))
}

pub async fn get_comments(
    State(state): State<AppState>,
    Path(post_id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    let exists: Option<i64> = sqlx::query_scalar("SELECT id FROM posts WHERE id = ?")
        .bind(post_id)
        .fetch_optional(&state.pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("Post not found.".into()));
    }
    let comments = fetch_comments(&state, post_id).await?;
    Ok(Json(json!({ "comments": comments })))
}

pub async fn fetch_comments(state: &AppState, post_id: i64) -> AppResult<Vec<CommentItem>> {
    let comments = sqlx::query_as::<_, CommentItem>(
        r#"
        SELECT c.id, c.post_id, c.user_id, u.username, u.avatar_url, c.body, c.created_at
        FROM comments c
        JOIN users u ON u.id = c.user_id
        WHERE c.post_id = ?
        ORDER BY c.created_at ASC, c.id ASC
        "#,
    )
    .bind(post_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(comments)
}

pub async fn add_comment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(post_id): Path<i64>,
    Json(req): Json<CreateCommentRequest>,
) -> AppResult<impl IntoResponse> {
    let body = req.body.trim().chars().take(400).collect::<String>();
    if body.is_empty() {
        return Err(AppError::BadRequest("Comment cannot be empty.".into()));
    }

    let owner_id: Option<i64> = sqlx::query_scalar("SELECT user_id FROM posts WHERE id = ?")
        .bind(post_id)
        .fetch_optional(&state.pool)
        .await?;
    let Some(owner_id) = owner_id else {
        return Err(AppError::NotFound("Post not found.".into()));
    };

    let comment_id: i64 = sqlx::query_scalar(
        "INSERT INTO comments (user_id, post_id, body) VALUES (?, ?, ?) RETURNING id",
    )
    .bind(user.id)
    .bind(post_id)
    .bind(&body)
    .fetch_one(&state.pool)
    .await?;

    if owner_id != user.id {
        sqlx::query(
            "INSERT INTO notifications (user_id, actor_id, type, post_id, comment_id) VALUES (?, ?, 'comment', ?, ?)",
        )
        .bind(owner_id)
        .bind(user.id)
        .bind(post_id)
        .bind(comment_id)
        .execute(&state.pool)
        .await?;
    }

    let comment = sqlx::query_as::<_, CommentItem>(
        r#"
        SELECT c.id, c.post_id, c.user_id, u.username, u.avatar_url, c.body, c.created_at
        FROM comments c
        JOIN users u ON u.id = c.user_id
        WHERE c.id = ?
        "#,
    )
    .bind(comment_id)
    .fetch_one(&state.pool)
    .await?;

    let comments_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM comments WHERE post_id = ?")
        .bind(post_id)
        .fetch_one(&state.pool)
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "comment": comment, "comments_count": comments_count })),
    ))
}
