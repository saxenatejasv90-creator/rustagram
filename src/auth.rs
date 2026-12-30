use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::async_trait;
use axum::extract::{FromRequestParts, State};
use axum::http::header::{AUTHORIZATION, COOKIE, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use chrono::{Duration, Utc};
use rand::RngCore;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::error::{AppError, AppResult};
use crate::models::MeResponse;
use crate::state::AppState;

pub const SESSION_COOKIE_NAME: &str = "rustagram_session";

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub bio: String,
    pub avatar_url: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct MaybeUser(pub Option<AuthUser>);

#[derive(Debug, Deserialize)]
pub struct SignupRequest {
    pub username: String,
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub bio: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMeRequest {
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
}

pub fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("password hashing failed: {e}")))
}

pub fn verify_password(password: &str, password_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(password_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn generate_session_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn extract_token_from_headers(headers: &HeaderMap) -> Option<String> {
    if let Some(auth) = headers.get(AUTHORIZATION).and_then(|v| v.to_str().ok()) {
        if let Some(bearer) = auth
            .strip_prefix("Bearer ")
            .or_else(|| auth.strip_prefix("bearer "))
        {
            let trimmed = bearer.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    for cookie_hdr in headers.get_all(COOKIE) {
        if let Ok(raw) = cookie_hdr.to_str() {
            for part in raw.split(';') {
                if let Some((k, v)) = part.trim().split_once('=') {
                    if k.trim() == SESSION_COOKIE_NAME {
                        let val = v.trim();
                        if !val.is_empty() {
                            return Some(val.to_string());
                        }
                    }
                }
            }
        }
    }
    None
}

pub async fn create_session(state: &AppState, user_id: i64) -> AppResult<String> {
    let raw_token = generate_session_token();
    let token_hash = hash_token(&raw_token);
    let expires_at = (Utc::now() + Duration::hours(state.session_ttl_hours))
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string();

    sqlx::query("INSERT INTO sessions (token_hash, user_id, expires_at) VALUES (?, ?, ?)")
        .bind(&token_hash)
        .bind(user_id)
        .bind(&expires_at)
        .execute(&state.pool)
        .await?;

    Ok(raw_token)
}

fn build_session_cookie(token: &str, max_age_secs: i64, secure: bool) -> HeaderValue {
    let secure_attr = if secure { "; Secure" } else { "" };
    let val = format!(
        "{SESSION_COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age_secs}{secure_attr}"
    );
    HeaderValue::from_str(&val).expect("valid cookie header")
}

fn build_clear_cookie(secure: bool) -> HeaderValue {
    let secure_attr = if secure { "; Secure" } else { "" };
    let val =
        format!("{SESSION_COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure_attr}");
    HeaderValue::from_str(&val).expect("valid cookie header")
}

pub async fn load_user_by_token(state: &AppState, token: &str) -> AppResult<Option<AuthUser>> {
    let token_hash = hash_token(token);
    let now = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let row = sqlx::query_as::<_, (i64, String, String, String, String, String)>(
        r#"
        SELECT u.id, u.username, u.email, u.bio, u.avatar_url, u.created_at
        FROM sessions s
        JOIN users u ON u.id = s.user_id
        WHERE s.token_hash = ? AND s.expires_at > ?
        "#,
    )
    .bind(&token_hash)
    .bind(&now)
    .fetch_optional(&state.pool)
    .await?;

    Ok(row.map(
        |(id, username, email, bio, avatar_url, created_at)| AuthUser {
            id,
            username,
            email,
            bio,
            avatar_url,
            created_at,
        },
    ))
}

#[async_trait]
impl FromRequestParts<AppState> for MaybeUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(token) = extract_token_from_headers(&parts.headers) else {
            return Ok(MaybeUser(None));
        };
        let user = load_user_by_token(state, &token).await?;
        Ok(MaybeUser(user))
    }
}

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let maybe = MaybeUser::from_request_parts(parts, state).await?;
        maybe
            .0
            .ok_or_else(|| AppError::Unauthorized("Please log in to continue.".into()))
    }
}

pub fn validate_username(raw: &str) -> AppResult<String> {
    let username = raw.trim().to_lowercase();
    if username.len() < 3 || username.len() > 24 {
        return Err(AppError::BadRequest(
            "Username must be between 3 and 24 characters.".into(),
        ));
    }
    if !username
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.')
    {
        return Err(AppError::BadRequest(
            "Username may only contain letters, numbers, underscores, and dots.".into(),
        ));
    }
    Ok(username)
}

pub async fn build_me_response(state: &AppState, user: &AuthUser) -> AppResult<MeResponse> {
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
    let posts_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM posts WHERE user_id = ?")
        .bind(user.id)
        .fetch_one(&state.pool)
        .await?;
    let unread_notifications: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM notifications WHERE user_id = ? AND read_at IS NULL",
    )
    .bind(user.id)
    .fetch_one(&state.pool)
    .await?;

    Ok(MeResponse {
        id: user.id,
        username: user.username.clone(),
        email: user.email.clone(),
        bio: user.bio.clone(),
        avatar_url: user.avatar_url.clone(),
        created_at: user.created_at.clone(),
        followers_count,
        following_count,
        posts_count,
        unread_notifications,
    })
}

pub async fn signup(
    State(state): State<AppState>,
    Json(req): Json<SignupRequest>,
) -> AppResult<impl IntoResponse> {
    let username = validate_username(&req.username)?;
    let email = req.email.trim().to_lowercase();
    if !email.contains('@') || email.len() < 5 {
        return Err(AppError::BadRequest(
            "Please provide a valid email address.".into(),
        ));
    }
    if req.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Password must be at least 6 characters long.".into(),
        ));
    }

    let existing: Option<i64> =
        sqlx::query_scalar("SELECT id FROM users WHERE LOWER(username) = ? OR LOWER(email) = ?")
            .bind(&username)
            .bind(&email)
            .fetch_optional(&state.pool)
            .await?;
    if existing.is_some() {
        return Err(AppError::Conflict(
            "An account with that username or email already exists.".into(),
        ));
    }

    let password_hash = hash_password(&req.password)?;
    let bio = req.bio.trim().chars().take(160).collect::<String>();
    let avatar_url = "/static/avatars/default.svg";

    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (username, email, password_hash, bio, avatar_url) VALUES (?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(&username)
    .bind(&email)
    .bind(&password_hash)
    .bind(&bio)
    .bind(avatar_url)
    .fetch_one(&state.pool)
    .await?;

    let token = create_session(&state, user_id).await?;
    let user = load_user_by_token(&state, &token)
        .await?
        .ok_or_else(|| AppError::Internal("failed to load newly created user".into()))?;
    let me = build_me_response(&state, &user).await?;

    let mut headers = HeaderMap::new();
    headers.insert(
        SET_COOKIE,
        build_session_cookie(&token, state.session_ttl_hours * 3600, state.cookie_secure),
    );
    Ok((
        StatusCode::CREATED,
        headers,
        Json(json!({ "token": token, "user": me })),
    ))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> AppResult<impl IntoResponse> {
    let identifier = req.username.trim().to_lowercase();
    if identifier.is_empty() || req.password.is_empty() {
        return Err(AppError::BadRequest(
            "Username/email and password are required.".into(),
        ));
    }

    let row = sqlx::query_as::<_, (i64, String, String, String, String, String, String)>(
        "SELECT id, username, email, password_hash, bio, avatar_url, created_at FROM users WHERE LOWER(username) = ? OR LOWER(email) = ?",
    )
    .bind(&identifier)
    .bind(&identifier)
    .fetch_optional(&state.pool)
    .await?;

    let Some((id, username, email, password_hash, bio, avatar_url, created_at)) = row else {
        return Err(AppError::Unauthorized(
            "Invalid username or password.".into(),
        ));
    };
    if !verify_password(&req.password, &password_hash) {
        return Err(AppError::Unauthorized(
            "Invalid username or password.".into(),
        ));
    }

    let token = create_session(&state, id).await?;
    let user = AuthUser {
        id,
        username,
        email,
        bio,
        avatar_url,
        created_at,
    };
    let me = build_me_response(&state, &user).await?;

    let mut headers = HeaderMap::new();
    headers.insert(
        SET_COOKIE,
        build_session_cookie(&token, state.session_ttl_hours * 3600, state.cookie_secure),
    );
    Ok((
        StatusCode::OK,
        headers,
        Json(json!({ "token": token, "user": me })),
    ))
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<impl IntoResponse> {
    if let Some(token) = extract_token_from_headers(&headers) {
        let token_hash = hash_token(&token);
        sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
            .bind(&token_hash)
            .execute(&state.pool)
            .await?;
    }
    let mut out_headers = HeaderMap::new();
    out_headers.insert(SET_COOKIE, build_clear_cookie(state.cookie_secure));
    Ok((StatusCode::OK, out_headers, Json(json!({ "ok": true }))))
}

pub async fn me(State(state): State<AppState>, user: AuthUser) -> AppResult<Json<MeResponse>> {
    Ok(Json(build_me_response(&state, &user).await?))
}

pub async fn update_me(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<UpdateMeRequest>,
) -> AppResult<Json<MeResponse>> {
    let bio = req
        .bio
        .map(|b| b.trim().chars().take(160).collect::<String>())
        .unwrap_or_else(|| user.bio.clone());
    let avatar_url = match req.avatar_url {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.starts_with("/static/avatars/") && !trimmed.contains("..") {
                trimmed.to_string()
            } else {
                return Err(AppError::BadRequest(
                    "Choose one of the built-in placeholder avatars.".into(),
                ));
            }
        }
        None => user.avatar_url.clone(),
    };

    sqlx::query("UPDATE users SET bio = ?, avatar_url = ? WHERE id = ?")
        .bind(&bio)
        .bind(&avatar_url)
        .bind(user.id)
        .execute(&state.pool)
        .await?;

    let updated = AuthUser {
        bio,
        avatar_url,
        ..user
    };
    Ok(Json(build_me_response(&state, &updated).await?))
}
