use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Redirect, Response};

use crate::auth::MaybeUser;
use crate::state::AppState;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn page_shell(
    title: &str,
    active_nav: &str,
    body_html: &str,
    page_script: &str,
    user: Option<(&str, &str, i64)>,
) -> Html<String> {
    let nav_active = |key: &str| if active_nav == key { "active" } else { "" };
    let (auth_nav_desktop, auth_nav_mobile, user_meta_json, profile_href) = match user {
        Some((username, avatar_url, unread)) => {
            let badge = if unread > 0 {
                format!(r#"<span class="nav-badge" id="nav-unread-badge">{unread}</span>"#)
            } else {
                r#"<span class="nav-badge hidden" id="nav-unread-badge">0</span>"#.to_string()
            };
            let prof_link = format!("/u/{}", esc(username));
            let desktop = format!(
                r#"<a href="/notifications" class="nav-item {n}" data-nav="notifications">
                    <span class="nav-icon">&#9825;</span>
                    <span class="nav-label">Notifications</span>
                    {badge}
                </a>
                <a href="/upload" class="nav-item {u}" data-nav="upload">
                    <span class="nav-icon">&#43;</span>
                    <span class="nav-label">Create</span>
                </a>
                <a href="{prof_link}" class="nav-item {p}" data-nav="profile">
                    <img src="{av}" alt="{un}" class="nav-avatar">
                    <span class="nav-label">Profile</span>
                </a>
                <button type="button" class="nav-item nav-btn" id="logout-btn">
                    <span class="nav-icon">&#8618;</span>
                    <span class="nav-label">Log out</span>
                </button>"#,
                n = nav_active("notifications"),
                u = nav_active("upload"),
                p = nav_active("profile"),
                av = esc(avatar_url),
                un = esc(username),
            );
            let mobile_top_right = format!(
                r#"<a href="/notifications" class="icon-btn notif-btn" aria-label="Notifications">&#9825; {m_badge}</a>"#,
                m_badge = if unread > 0 {
                    format!(r#"<span class="dot-badge" id="mobile-unread-dot">{unread}</span>"#)
                } else {
                    r#"<span class="dot-badge hidden" id="mobile-unread-dot">0</span>"#.to_string()
                }
            );
            let meta = serde_json::json!({
                "username": username,
                "avatar_url": avatar_url,
                "unread_notifications": unread
            })
            .to_string();
            (desktop, mobile_top_right, meta, prof_link)
        }
        None => {
            let desktop = format!(
                r#"<a href="/login" class="nav-item {l}">
                    <span class="nav-icon">&#10140;</span>
                    <span class="nav-label">Log in</span>
                </a>
                <a href="/signup" class="nav-item {s}">
                    <span class="nav-icon">&#10022;</span>
                    <span class="nav-label">Sign up</span>
                </a>"#,
                l = nav_active("login"),
                s = nav_active("signup"),
            );
            let mobile_top = r#"<a href="/login" class="btn-pill btn-sm">Log in</a>"#.to_string();
            (desktop, mobile_top, "null".to_string(), "/login".to_string())
        }
    };

    Html(format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="dark">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  <title>{title} — Rustagram</title>
  <link rel="stylesheet" href="/static/css/app.css">
  <script>
    (function() {{
      var t = localStorage.getItem('rustagram_theme');
      if (t === 'light' || t === 'dark') {{
        document.documentElement.setAttribute('data-theme', t);
      }}
    }})();
    window.__RUSTAGRAM_USER__ = {user_meta_json};
  </script>
</head>
<body class="{body_class}">
  <header class="mobile-topbar">
    <a href="/" class="brand-wordmark">Rustagram</a>
    <div class="topbar-actions">
      <button type="button" class="icon-btn" id="theme-toggle-mobile" aria-label="Toggle theme">&#9790;</button>
      {auth_nav_mobile}
    </div>
  </header>

  <div class="app-shell">
    <aside class="sidebar">
      <a href="/" class="brand-wordmark sidebar-brand">Rustagram</a>
      <nav class="sidebar-nav">
        <a href="/" class="nav-item {h}">
          <span class="nav-icon">&#8962;</span>
          <span class="nav-label">Home</span>
        </a>
        <a href="/explore" class="nav-item {e}">
          <span class="nav-icon">&#9906;</span>
          <span class="nav-label">Explore</span>
        </a>
        <a href="/reels" class="nav-item {r}">
          <span class="nav-icon">&#9655;</span>
          <span class="nav-label">Reels</span>
        </a>
        {auth_nav_desktop}
      </nav>
      <div class="sidebar-footer">
        <button type="button" class="nav-item nav-btn" id="theme-toggle">
          <span class="nav-icon">&#9790;</span>
          <span class="nav-label">Appearance</span>
        </button>
        <p class="demo-note">Pure Rust + Axum + SQLx<br>Fake ffmpeg videos only</p>
      </div>
    </aside>

    <main class="main-content">
      {body_html}
    </main>
  </div>

  <nav class="mobile-bottom-nav">
    <a href="/" class="bottom-item {h}" aria-label="Home">&#8962;</a>
    <a href="/explore" class="bottom-item {e}" aria-label="Explore">&#9906;</a>
    <a href="/upload" class="bottom-item {u}" aria-label="Create">&#43;</a>
    <a href="/reels" class="bottom-item {r}" aria-label="Reels">&#9655;</a>
    <a href="{profile_href}" class="bottom-item {p}" aria-label="Profile">&#9786;</a>
  </nav>

  <div id="toast" class="toast hidden" role="status" aria-live="polite"></div>

  <div id="story-modal" class="modal hidden" aria-hidden="true">
    <div class="modal-backdrop" data-close-story></div>
    <div class="story-viewer">
      <div class="story-progress-bars" id="story-progress-bars"></div>
      <div class="story-header">
        <div class="story-author">
          <img id="story-avatar" src="/static/avatars/default.svg" alt="" class="avatar-xs">
          <span id="story-username"></span>
          <span class="muted" id="story-time"></span>
        </div>
        <button type="button" class="icon-btn story-close" data-close-story aria-label="Close">&times;</button>
      </div>
      <video id="story-video" playsinline autoplay muted></video>
      <button type="button" class="story-nav-btn prev" id="story-prev" aria-label="Previous story">&#8249;</button>
      <button type="button" class="story-nav-btn next" id="story-next" aria-label="Next story">&#8250;</button>
    </div>
  </div>

  <div id="comments-modal" class="modal hidden" aria-hidden="true">
    <div class="modal-backdrop" data-close-comments></div>
    <div class="sheet-card">
      <div class="sheet-header">
        <h3>Comments</h3>
        <button type="button" class="icon-btn" data-close-comments aria-label="Close">&times;</button>
      </div>
      <div id="modal-comments-list" class="comments-scroll"></div>
      <form id="modal-comment-form" class="comment-form">
        <input type="text" id="modal-comment-input" placeholder="Add a comment..." maxlength="400" required>
        <button type="submit" class="btn-link">Post</button>
      </form>
    </div>
  </div>

  <script src="/static/js/app.js"></script>
  {page_script}
</body>
</html>"#,
        title = esc(title),
        body_class = if active_nav == "reels" { "page-reels" } else { "" },
        h = nav_active("home"),
        e = nav_active("explore"),
        r = nav_active("reels"),
        u = nav_active("upload"),
        p = nav_active("profile"),
    ))
}

async fn unread_count_for(state: &AppState, user_id: i64) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM notifications WHERE user_id = ? AND read_at IS NULL")
        .bind(user_id)
        .fetch_one(&state.pool)
        .await
        .unwrap_or(0)
}

async fn user_tuple(
    state: &AppState,
    user: Option<&crate::auth::AuthUser>,
) -> Option<(String, String, i64)> {
    let u = user?;
    let unread = unread_count_for(state, u.id).await;
    Some((u.username.clone(), u.avatar_url.clone(), unread))
}

pub async fn home_page(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
) -> Html<String> {
    let ut = user_tuple(&state, user.as_ref()).await;
    let ut_ref = ut.as_ref().map(|(u, a, n)| (u.as_str(), a.as_str(), *n));

    let body = r#"
    <div class="feed-layout">
      <div class="feed-column">
        <section class="stories-strip" id="stories-strip" aria-label="Stories">
          <div class="loading-pill">Loading stories...</div>
        </section>
        <section id="feed-list" class="feed-list">
          <div class="skeleton-card"></div>
          <div class="skeleton-card"></div>
        </section>
      </div>
      <aside class="right-rail">
        <div class="rail-card" id="rail-account"></div>
        <div class="rail-card">
          <div class="rail-header">
            <span class="muted">Suggested for you</span>
            <a href="/explore" class="btn-link">See all</a>
          </div>
          <div id="suggested-rail" class="suggested-list">
            <p class="muted small">Loading creators...</p>
          </div>
        </div>
        <p class="muted tiny">Rustagram MVP &middot; Demo accounts: <strong>alice</strong>, <strong>bob</strong>, <strong>carol</strong> (password: <code>password123</code>)</p>
      </aside>
    </div>"#;

    page_shell(
        "Home",
        "home",
        body,
        "<script>Rustagram.initFeedPage();</script>",
        ut_ref,
    )
}

pub async fn reels_page(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
) -> Html<String> {
    let ut = user_tuple(&state, user.as_ref()).await;
    let ut_ref = ut.as_ref().map(|(u, a, n)| (u.as_str(), a.as_str(), *n));

    let body = r#"
    <div class="reels-viewport" id="reels-viewport">
      <div class="reels-loading">Loading Reels...</div>
    </div>"#;

    page_shell(
        "Reels",
        "reels",
        body,
        "<script>Rustagram.initReelsPage();</script>",
        ut_ref,
    )
}

pub async fn explore_page(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
) -> Html<String> {
    let ut = user_tuple(&state, user.as_ref()).await;
    let ut_ref = ut.as_ref().map(|(u, a, n)| (u.as_str(), a.as_str(), *n));

    let body = r#"
    <div class="container">
      <div class="search-bar-wrap">
        <input type="search" id="search-input" class="search-input" placeholder="Search users by username or bio..." autocomplete="off">
      </div>
      <section id="search-results" class="search-results hidden"></section>

      <section class="section-block">
        <h2 class="section-title">Trending creators</h2>
        <div id="suggested-grid" class="creators-strip">
          <div class="muted small">Loading creators...</div>
        </div>
      </section>

      <section class="section-block">
        <h2 class="section-title">Explore videos</h2>
        <div id="explore-grid" class="media-grid">
          <div class="muted small">Loading explore feed...</div>
        </div>
      </section>
    </div>"#;

    page_shell(
        "Explore",
        "explore",
        body,
        "<script>Rustagram.initExplorePage();</script>",
        ut_ref,
    )
}

pub async fn profile_page(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
    Path(username): Path<String>,
) -> Html<String> {
    let ut = user_tuple(&state, user.as_ref()).await;
    let ut_ref = ut.as_ref().map(|(u, a, n)| (u.as_str(), a.as_str(), *n));
    let safe_un = esc(&username);

    let body = format!(
        r#"
    <div class="container" data-profile-username="{safe_un}" id="profile-root">
      <div class="loading-pill">Loading profile...</div>
    </div>
    <div id="edit-profile-modal" class="modal hidden" aria-hidden="true">
      <div class="modal-backdrop" data-close-edit-profile></div>
      <div class="sheet-card">
        <div class="sheet-header">
          <h3>Edit profile</h3>
          <button type="button" class="icon-btn" data-close-edit-profile>&times;</button>
        </div>
        <form id="edit-profile-form" class="stack-form">
          <label class="field-label">Bio
            <textarea id="edit-bio" rows="3" maxlength="160" placeholder="Write a short bio..."></textarea>
          </label>
          <div class="field-label">Placeholder avatar
            <div class="avatar-picker" id="avatar-picker">
              <button type="button" data-avatar="/static/avatars/alice.svg"><img src="/static/avatars/alice.svg" alt="Avatar A"></button>
              <button type="button" data-avatar="/static/avatars/bob.svg"><img src="/static/avatars/bob.svg" alt="Avatar B"></button>
              <button type="button" data-avatar="/static/avatars/carol.svg"><img src="/static/avatars/carol.svg" alt="Avatar C"></button>
              <button type="button" data-avatar="/static/avatars/dave.svg"><img src="/static/avatars/dave.svg" alt="Avatar D"></button>
              <button type="button" data-avatar="/static/avatars/maya.svg"><img src="/static/avatars/maya.svg" alt="Avatar M"></button>
              <button type="button" data-avatar="/static/avatars/default.svg"><img src="/static/avatars/default.svg" alt="Default"></button>
            </div>
          </div>
          <button type="submit" class="btn-primary">Save changes</button>
        </form>
      </div>
    </div>"#
    );

    page_shell(
        &format!("@{username}"),
        "profile",
        &body,
        "<script>Rustagram.initProfilePage();</script>",
        ut_ref,
    )
}

pub async fn post_page(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
    Path(post_id): Path<i64>,
) -> Html<String> {
    let ut = user_tuple(&state, user.as_ref()).await;
    let ut_ref = ut.as_ref().map(|(u, a, n)| (u.as_str(), a.as_str(), *n));

    let body = format!(
        r#"<div class="container" id="post-detail-root" data-post-id="{post_id}">
      <div class="loading-pill">Loading post...</div>
    </div>"#
    );

    page_shell(
        "Post",
        "home",
        &body,
        "<script>Rustagram.initPostDetailPage();</script>",
        ut_ref,
    )
}

pub async fn upload_page(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
) -> Response {
    if user.is_none() {
        return Redirect::to("/login?next=/upload").into_response();
    }
    let ut = user_tuple(&state, user.as_ref()).await;
    let ut_ref = ut.as_ref().map(|(u, a, n)| (u.as_str(), a.as_str(), *n));

    let body = r#"
    <div class="container narrow">
      <div class="card">
        <h1 class="page-title">Create new video post</h1>
        <p class="muted small">Upload a local MP4, WebM, or MOV video (max 25 MB). Saved locally to <code>static/videos/uploads/</code>.</p>
        <form id="upload-form" class="stack-form">
          <label class="dropzone" id="dropzone">
            <input type="file" id="video-file" name="video" accept="video/mp4,video/webm,video/quicktime,.mp4,.webm,.mov" required>
            <div id="dropzone-placeholder">
              <div class="drop-icon">&#127909;</div>
              <strong>Tap to choose a video</strong>
              <span class="muted small">MP4 / WebM / MOV &middot; up to 25 MB</span>
            </div>
            <video id="upload-preview" class="hidden" controls muted loop playsinline></video>
          </label>
          <label class="field-label">Caption
            <textarea id="upload-caption" name="caption" rows="3" maxlength="500" placeholder="Write a caption..."></textarea>
          </label>
          <label class="checkbox-row">
            <input type="checkbox" id="upload-is-reel" name="is_reel" checked>
            <span>Also feature in Reels vertical feed</span>
          </label>
          <div id="upload-error" class="alert-error hidden"></div>
          <button type="submit" class="btn-primary" id="upload-submit">Share video</button>
        </form>
      </div>
    </div>"#;

    page_shell(
        "Create",
        "upload",
        body,
        "<script>Rustagram.initUploadPage();</script>",
        ut_ref,
    )
    .into_response()
}

pub async fn notifications_page(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
) -> Response {
    if user.is_none() {
        return Redirect::to("/login?next=/notifications").into_response();
    }
    let ut = user_tuple(&state, user.as_ref()).await;
    let ut_ref = ut.as_ref().map(|(u, a, n)| (u.as_str(), a.as_str(), *n));

    let body = r#"
    <div class="container narrow">
      <div class="page-head">
        <h1 class="page-title">Notifications</h1>
        <button type="button" class="btn-secondary" id="mark-read-btn">Mark all read</button>
      </div>
      <div id="notifications-list" class="card notif-list">
        <div class="loading-pill">Loading notifications...</div>
      </div>
    </div>"#;

    page_shell(
        "Notifications",
        "notifications",
        body,
        "<script>Rustagram.initNotificationsPage();</script>",
        ut_ref,
    )
    .into_response()
}

pub async fn login_page(
    State(_state): State<AppState>,
    MaybeUser(user): MaybeUser,
) -> Response {
    if user.is_some() {
        return Redirect::to("/").into_response();
    }
    let body = r#"
    <div class="auth-wrap">
      <div class="card auth-card">
        <div class="brand-wordmark center">Rustagram</div>
        <p class="muted center small">Sign in to watch, like, comment, and upload demo reels.</p>
        <form id="login-form" class="stack-form">
          <label class="field-label">Username or email
            <input type="text" id="login-username" placeholder="alice" required autocomplete="username">
          </label>
          <label class="field-label">Password
            <input type="password" id="login-password" placeholder="password123" required autocomplete="current-password">
          </label>
          <div id="auth-error" class="alert-error hidden"></div>
          <button type="submit" class="btn-primary">Log in</button>
        </form>
        <div class="demo-creds">
          <strong>Demo accounts</strong> (password: <code>password123</code>):
          <div class="demo-chips">
            <button type="button" class="chip" data-fill-user="alice">alice</button>
            <button type="button" class="chip" data-fill-user="bob">bob</button>
            <button type="button" class="chip" data-fill-user="carol">carol</button>
          </div>
        </div>
        <p class="center small muted">Don't have an account? <a href="/signup" class="btn-link">Sign up</a></p>
      </div>
    </div>"#;

    (
        StatusCode::OK,
        page_shell(
            "Log in",
            "login",
            body,
            "<script>Rustagram.initLoginPage();</script>",
            None,
        ),
    )
        .into_response()
}

pub async fn signup_page(
    State(state): State<AppState>,
    MaybeUser(user): MaybeUser,
) -> Response {
    let _ = state;
    if user.is_some() {
        return Redirect::to("/").into_response();
    }
    let body = r#"
    <div class="auth-wrap">
      <div class="card auth-card">
        <div class="brand-wordmark center">Rustagram</div>
        <p class="muted center small">Create your account to share fake video loops.</p>
        <form id="signup-form" class="stack-form">
          <label class="field-label">Username
            <input type="text" id="signup-username" placeholder="alex_rust" minlength="3" maxlength="24" required autocomplete="username">
          </label>
          <label class="field-label">Email
            <input type="email" id="signup-email" placeholder="alex@example.com" required autocomplete="email">
          </label>
          <label class="field-label">Password
            <input type="password" id="signup-password" placeholder="At least 6 characters" minlength="6" required autocomplete="new-password">
          </label>
          <label class="field-label">Bio (optional)
            <input type="text" id="signup-bio" placeholder="Building cool stuff in Rust" maxlength="160">
          </label>
          <div id="auth-error" class="alert-error hidden"></div>
          <button type="submit" class="btn-primary">Create account</button>
        </form>
        <p class="center small muted">Already have an account? <a href="/login" class="btn-link">Log in</a></p>
      </div>
    </div>"#;

    (
        StatusCode::OK,
        page_shell(
            "Sign up",
            "signup",
            body,
            "<script>Rustagram.initSignupPage();</script>",
            None,
        ),
    )
        .into_response()
}
