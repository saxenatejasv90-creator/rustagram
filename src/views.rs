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

fn svg_home(active: bool) -> &'static str {
    if active {
        r#"<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M22 23h-6.001a1 1 0 0 1-1-1v-5.455a2.997 2.997 0 1 0-5.993 0V22a1 1 0 0 1-1 1H2a1 1 0 0 1-1-1V11.543a1.002 1.002 0 0 1 .31-.724l10-9.543a1.001 1.001 0 0 1 1.38 0l10 9.543a1.002 1.002 0 0 1 .31.724V22a1 1 0 0 1-1 1Z"/></svg>"#
    } else {
        r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9.005 16.545a2.997 2.997 0 0 1 2.997-2.997A2.997 2.997 0 0 1 15 16.545V22h7V11.543L12 2 2 11.543V22h7.005Z"/></svg>"#
    }
}

fn svg_search(active: bool) -> &'static str {
    if active {
        r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="10.5" cy="10.5" r="7.5"/><path d="M21 21l-5.2-5.2"/></svg>"#
    } else {
        r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="10.5" cy="10.5" r="7.5"/><path d="M21 21l-5.2-5.2"/></svg>"#
    }
}

fn svg_explore(active: bool) -> &'static str {
    if active {
        r#"<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12 1a11 11 0 1 0 11 11A11.013 11.013 0 0 0 12 1Zm4.4 7.6-2.4 5.9-5.9 2.4a.5.5 0 0 1-.65-.65l2.4-5.9 5.9-2.4a.5.5 0 0 1 .65.65Z"/></svg>"#
    } else {
        r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/></svg>"#
    }
}

fn svg_reels(active: bool) -> &'static str {
    if active {
        r#"<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M17.002 2H7a5 5 0 0 0-5 5v10a5 5 0 0 0 5 5h10a5 5 0 0 0 5-5V7a5 5 0 0 0-5-5ZM9.7 16.6V10.4a.8.8 0 0 1 1.22-.68l5.1 3.1a.8.8 0 0 1 0 1.36l-5.1 3.1a.8.8 0 0 1-1.22-.68Z"/><path stroke="var(--bg)" stroke-width="1.6" d="M2.2 7.5h19.6M8.4 2.2l2.1 5.3M14.3 2.2l2.1 5.3"/></svg>"#
    } else {
        r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2.5" y="2.5" width="19" height="19" rx="5"/><path d="M2.5 7.5h19M8 2.5l2.5 5M14 2.5l2.5 5"/><path fill="currentColor" stroke="none" d="M10 11.1a.6.6 0 0 1 .9-.52l4.4 2.55a.6.6 0 0 1 0 1.04l-4.4 2.55a.6.6 0 0 1-.9-.52v-5.1Z"/></svg>"#
    }
}

fn svg_heart(active: bool) -> &'static str {
    if active {
        r#"<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M16.792 3.904A4.989 4.989 0 0 1 21.5 9.122c0 3.072-2.652 4.959-5.197 7.222-2.512 2.243-3.865 3.469-4.303 3.752-.477-.309-2.143-1.823-4.303-3.752C5.141 14.072 2.5 12.167 2.5 9.122a4.989 4.989 0 0 1 4.708-5.218 4.21 4.21 0 0 1 3.675 1.941c.84 1.175.98 1.763 1.12 1.763s.278-.588 1.11-1.766a4.17 4.17 0 0 1 3.679-1.938Z"/></svg>"#
    } else {
        r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16.792 3.904A4.989 4.989 0 0 1 21.5 9.122c0 3.072-2.652 4.959-5.197 7.222-2.512 2.243-3.865 3.469-4.303 3.752-.477-.309-2.143-1.823-4.303-3.752C5.141 14.072 2.5 12.167 2.5 9.122a4.989 4.989 0 0 1 4.708-5.218 4.21 4.21 0 0 1 3.675 1.941c.84 1.175.98 1.763 1.12 1.763s.278-.588 1.11-1.766a4.17 4.17 0 0 1 3.679-1.938Z"/></svg>"#
    }
}

fn svg_create(active: bool) -> &'static str {
    if active {
        r#"<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><rect x="2.5" y="2.5" width="19" height="19" rx="5" fill="currentColor"/><path d="M12 7.5v9M7.5 12h9" stroke="var(--bg)" stroke-width="2" stroke-linecap="round"/></svg>"#
    } else {
        r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2.5" y="2.5" width="19" height="19" rx="5"/><path d="M12 7.5v9M7.5 12h9"/></svg>"#
    }
}

fn svg_menu() -> &'static str {
    r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M3 6h18M3 12h18M3 18h18"/></svg>"#
}

fn svg_user() -> &'static str {
    r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="8" r="4"/><path d="M4.5 20.5a7.5 7.5 0 0 1 15 0"/></svg>"#
}

fn svg_close() -> &'static str {
    r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M18 6 6 18M6 6l12 12"/></svg>"#
}

fn svg_chevron_l() -> &'static str {
    r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m15 18-6-6 6-6"/></svg>"#
}

fn svg_chevron_r() -> &'static str {
    r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m9 18 6-6-6-6"/></svg>"#
}

fn svg_brand_mark() -> &'static str {
    r#"<svg class="brand-glyph" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" aria-hidden="true"><rect x="2.5" y="2.5" width="19" height="19" rx="5.5"/><circle cx="12" cy="12" r="4.2"/><circle cx="17.5" cy="6.6" r="1.15" fill="currentColor" stroke="none"/></svg>"#
}

fn svg_vol_off() -> &'static str {
    r#"<svg class="ic ic-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M11 5 6 9H2v6h4l5 4V5Z"/><path d="m22 9-6 6M16 9l6 6"/></svg>"#
}

fn page_shell(
    title: &str,
    active_nav: &str,
    body_html: &str,
    page_script: &str,
    user: Option<(&str, &str, i64)>,
) -> Html<String> {
    let is_active = |key: &str| active_nav == key;
    let cls_active = |key: &str| if is_active(key) { "active" } else { "" };

    let (auth_nav_desktop, mobile_top_right, mobile_profile_icon, more_menu_auth, user_meta_json, profile_href) =
        match user {
            Some((username, avatar_url, unread)) => {
                let badge = if unread > 0 {
                    format!(r#"<span class="nav-badge" id="nav-unread-badge">{unread}</span>"#)
                } else {
                    r#"<span class="nav-badge hidden" id="nav-unread-badge">0</span>"#.to_string()
                };
                let mobile_dot = if unread > 0 {
                    r#"<span class="dot-indicator" id="mobile-unread-dot"></span>"#.to_string()
                } else {
                    r#"<span class="dot-indicator hidden" id="mobile-unread-dot"></span>"#.to_string()
                };
                let prof_link = format!("/u/{}", esc(username));
                let desktop = format!(
                    r#"<a href="/notifications" class="nav-item {n}" data-nav="notifications">
                        <span class="nav-ic-wrap">{heart}{badge}</span>
                        <span class="nav-label">Notifications</span>
                    </a>
                    <a href="/upload" class="nav-item {u}" data-nav="upload">
                        <span class="nav-ic-wrap">{create}</span>
                        <span class="nav-label">Create</span>
                    </a>
                    <a href="{prof_link}" class="nav-item {p}" data-nav="profile">
                        <span class="nav-ic-wrap"><img src="{av}" alt="{un}" class="nav-avatar {p_ring}"></span>
                        <span class="nav-label">Profile</span>
                    </a>"#,
                    n = cls_active("notifications"),
                    u = cls_active("upload"),
                    p = cls_active("profile"),
                    p_ring = if is_active("profile") { "nav-avatar-active" } else { "" },
                    heart = svg_heart(is_active("notifications")),
                    create = svg_create(is_active("upload")),
                    av = esc(avatar_url),
                    un = esc(username),
                );
                let top_right = format!(
                    r#"<a href="/upload" class="icon-btn" aria-label="Create post">{create}</a>
                    <a href="/notifications" class="icon-btn notif-btn" aria-label="Notifications">{heart}{mobile_dot}</a>"#,
                    create = svg_create(is_active("upload")),
                    heart = svg_heart(is_active("notifications")),
                );
                let mob_prof = format!(
                    r#"<img src="{av}" alt="{un}" class="bottom-avatar {p_ring}">"#,
                    av = esc(avatar_url),
                    un = esc(username),
                    p_ring = if is_active("profile") { "bottom-avatar-active" } else { "" },
                );
                let menu_auth = r#"<button type="button" class="popover-item popover-danger" id="logout-btn">Log out</button>"#.to_string();
                let meta = serde_json::json!({
                    "username": username,
                    "avatar_url": avatar_url,
                    "unread_notifications": unread
                })
                .to_string();
                (desktop, top_right, mob_prof, menu_auth, meta, prof_link)
            }
            None => {
                let desktop = format!(
                    r#"<a href="/login" class="nav-item {l}">
                        <span class="nav-ic-wrap">{user_ic}</span>
                        <span class="nav-label">Log in</span>
                    </a>"#,
                    l = cls_active("login"),
                    user_ic = svg_user(),
                );
                let top_right = r#"<a href="/login" class="btn-solid btn-sm">Log in</a>"#.to_string();
                let mob_prof = svg_user().to_string();
                let menu_auth = r#"<a href="/login" class="popover-item">Log in</a><a href="/signup" class="popover-item">Sign up</a>"#.to_string();
                (desktop, top_right, mob_prof, menu_auth, "null".to_string(), "/login".to_string())
            }
        };

    Html(format!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="dark">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  <title>{title} · Rustagram</title>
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
    <a href="/" class="brand-link" aria-label="Rustagram home">
      {brand_mark}
      <span class="brand-wordmark">Rustagram</span>
    </a>
    <div class="topbar-actions">
      {mobile_top_right}
    </div>
  </header>

  <div class="app-shell">
    <aside class="sidebar">
      <a href="/" class="brand-link sidebar-brand" aria-label="Rustagram home">
        {brand_mark}
        <span class="brand-wordmark">Rustagram</span>
      </a>
      <nav class="sidebar-nav" aria-label="Primary">
        <a href="/" class="nav-item {h}">
          <span class="nav-ic-wrap">{ic_home}</span>
          <span class="nav-label">Home</span>
        </a>
        <a href="/explore" class="nav-item {e}">
          <span class="nav-ic-wrap">{ic_search}</span>
          <span class="nav-label">Search</span>
        </a>
        <a href="/explore" class="nav-item {ex}">
          <span class="nav-ic-wrap">{ic_explore}</span>
          <span class="nav-label">Explore</span>
        </a>
        <a href="/reels" class="nav-item {r}">
          <span class="nav-ic-wrap">{ic_reels}</span>
          <span class="nav-label">Reels</span>
        </a>
        {auth_nav_desktop}
      </nav>
      <div class="sidebar-footer">
        <div class="more-menu-wrap">
          <div class="popover-menu hidden" id="more-popover" role="menu">
            <button type="button" class="popover-item" id="theme-toggle">Switch appearance</button>
            <a href="/explore" class="popover-item">Suggested creators</a>
            {more_menu_auth}
          </div>
          <button type="button" class="nav-item nav-btn" id="more-btn" aria-expanded="false" aria-controls="more-popover">
            <span class="nav-ic-wrap">{ic_menu}</span>
            <span class="nav-label">More</span>
          </button>
        </div>
      </div>
    </aside>

    <main class="main-content">
      {body_html}
    </main>
  </div>

  <nav class="mobile-bottom-nav" aria-label="Mobile navigation">
    <a href="/" class="bottom-item {h}" aria-label="Home">{ic_home}</a>
    <a href="/explore" class="bottom-item {e}" aria-label="Explore">{ic_search}</a>
    <a href="/reels" class="bottom-item {r}" aria-label="Reels">{ic_reels}</a>
    <a href="/upload" class="bottom-item {u}" aria-label="Create">{ic_create}</a>
    <a href="{profile_href}" class="bottom-item {p}" aria-label="Profile">{mobile_profile_icon}</a>
  </nav>

  <div id="toast" class="toast hidden" role="status" aria-live="polite"></div>

  <!-- Story Viewer Modal -->
  <div id="story-modal" class="modal hidden" aria-hidden="true">
    <div class="modal-backdrop story-backdrop" data-close-story></div>
    <div class="story-stage">
      <div class="story-top-brand">
        <a href="/" class="brand-link brand-on-dark">{brand_mark}<span class="brand-wordmark">Rustagram</span></a>
        <button type="button" class="icon-btn story-close-global" data-close-story aria-label="Close">{ic_close}</button>
      </div>
      <div class="story-peek prev-peek hidden" id="story-peek-prev"></div>
      <div class="story-viewer" id="story-viewer">
        <div class="story-progress-bars" id="story-progress-bars"></div>
        <div class="story-header">
          <a href="#" id="story-author-link" class="story-author">
            <img id="story-avatar" src="/static/avatars/default.svg" alt="" class="avatar-xs">
            <span id="story-username"></span>
            <span class="story-time" id="story-time"></span>
          </a>
          <div class="story-header-controls">
            <button type="button" class="story-ctrl-ic" id="story-pause-btn" aria-label="Pause"></button>
            <button type="button" class="story-ctrl-ic" id="story-mute-btn" aria-label="Toggle sound">{ic_vol_off}</button>
            <button type="button" class="story-ctrl-ic story-close-mobile" data-close-story aria-label="Close">{ic_close}</button>
          </div>
        </div>
        <video id="story-video" playsinline autoplay muted></video>
        <div class="story-tap-zone left" id="story-tap-prev" aria-hidden="true"></div>
        <div class="story-tap-zone right" id="story-tap-next" aria-hidden="true"></div>
        <div class="story-reply-bar">
          <form id="story-reply-form" class="story-reply-form">
            <input type="text" id="story-reply-input" placeholder="Send a quick reply..." maxlength="160">
            <button type="submit" class="story-reply-send" aria-label="Send reply">Send</button>
          </form>
          <button type="button" class="story-like-btn" id="story-like-btn" aria-label="React with heart">{ic_heart_off}</button>
        </div>
      </div>
      <div class="story-peek next-peek hidden" id="story-peek-next"></div>
      <button type="button" class="story-nav-btn prev" id="story-prev" aria-label="Previous story">{ic_chev_l}</button>
      <button type="button" class="story-nav-btn next" id="story-next" aria-label="Next story">{ic_chev_r}</button>
    </div>
  </div>

  <!-- Comments Bottom Sheet / Modal -->
  <div id="comments-modal" class="modal hidden" aria-hidden="true">
    <div class="modal-backdrop" data-close-comments></div>
    <div class="sheet-card">
      <div class="sheet-grabber"></div>
      <div class="sheet-header">
        <h3>Comments</h3>
        <button type="button" class="icon-btn" data-close-comments aria-label="Close">{ic_close}</button>
      </div>
      <div id="modal-comments-list" class="comments-scroll"></div>
      <form id="modal-comment-form" class="comment-form">
        <input type="text" id="modal-comment-input" placeholder="Add a comment..." maxlength="400" required>
        <button type="submit" class="btn-text-accent" disabled>Post</button>
      </form>
    </div>
  </div>

  <!-- Post Options Menu Sheet -->
  <div id="options-modal" class="modal hidden" aria-hidden="true">
    <div class="modal-backdrop" data-close-options></div>
    <div class="options-card" id="options-card"></div>
  </div>

  <script src="/static/js/app.js"></script>
  {page_script}
</body>
</html>"##,
        title = esc(title),
        body_class = if active_nav == "reels" {
            "page-reels"
        } else if active_nav == "login" || active_nav == "signup" {
            "page-auth"
        } else {
            ""
        },
        brand_mark = svg_brand_mark(),
        h = cls_active("home"),
        e = cls_active("explore"),
        ex = "",
        r = cls_active("reels"),
        u = cls_active("upload"),
        p = cls_active("profile"),
        ic_home = svg_home(is_active("home")),
        ic_search = svg_search(is_active("explore")),
        ic_explore = svg_explore(is_active("explore")),
        ic_reels = svg_reels(is_active("reels")),
        ic_create = svg_create(is_active("upload")),
        ic_menu = svg_menu(),
        ic_close = svg_close(),
        ic_chev_l = svg_chevron_l(),
        ic_chev_r = svg_chevron_r(),
        ic_vol_off = svg_vol_off(),
        ic_heart_off = svg_heart(false),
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
          <div class="story-skeleton"></div>
          <div class="story-skeleton"></div>
          <div class="story-skeleton"></div>
          <div class="story-skeleton"></div>
        </section>
        <section id="feed-list" class="feed-list" aria-label="Feed">
          <div class="skeleton-post"></div>
          <div class="skeleton-post"></div>
        </section>
      </div>
      <aside class="right-rail">
        <div id="rail-account" class="rail-account"></div>
        <div class="rail-section">
          <div class="rail-header">
            <span class="rail-heading">Suggested for you</span>
            <a href="/explore" class="rail-see-all">See all</a>
          </div>
          <div id="suggested-rail" class="suggested-list"></div>
        </div>
        <footer class="rail-footer">
          <span>Rustagram · Local demo</span>
          <span>Accounts: alice, bob, carol · password123</span>
        </footer>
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
    <div class="reels-topbar">
      <span>Reels</span>
      <a href="/upload" class="reels-cam-btn" aria-label="Create reel">
        <svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3Z"/><circle cx="12" cy="13" r="3"/></svg>
      </a>
    </div>
    <div class="reels-viewport" id="reels-viewport">
      <div class="reels-loading">Loading Reels</div>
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
    <div class="container explore-container">
      <div class="search-wrap">
        <div class="search-field">
          <svg class="ic search-ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="10.5" cy="10.5" r="7.5"/><path d="M21 21l-5.2-5.2"/></svg>
          <input type="search" id="search-input" class="search-input" placeholder="Search" autocomplete="off" aria-label="Search users">
          <button type="button" class="search-clear hidden" id="search-clear" aria-label="Clear search">
            <svg class="ic ic-xs" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>
          </button>
        </div>
        <section id="search-results" class="search-dropdown hidden"></section>
      </div>

      <section class="suggested-strip-wrap">
        <div class="section-row">
          <h2 class="section-heading">Suggested accounts</h2>
        </div>
        <div id="suggested-grid" class="creators-strip"></div>
      </section>

      <section class="explore-grid-wrap">
        <div id="explore-grid" class="ig-grid explore-grid"></div>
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
    <div class="container profile-container" data-profile-username="{safe_un}" id="profile-root">
      <div class="loading-pill">Loading profile</div>
    </div>
    <div id="edit-profile-modal" class="modal hidden" aria-hidden="true">
      <div class="modal-backdrop" data-close-edit-profile></div>
      <div class="sheet-card">
        <div class="sheet-header">
          <h3>Edit profile</h3>
          <button type="button" class="icon-btn" data-close-edit-profile aria-label="Close">{ic_close}</button>
        </div>
        <form id="edit-profile-form" class="stack-form">
          <label class="field-label">Bio
            <textarea id="edit-bio" rows="3" maxlength="160" placeholder="Bio"></textarea>
          </label>
          <div class="field-label">Avatar
            <div class="avatar-picker" id="avatar-picker">
              <button type="button" data-avatar="/static/avatars/alice.svg"><img src="/static/avatars/alice.svg" alt="Avatar A"></button>
              <button type="button" data-avatar="/static/avatars/bob.svg"><img src="/static/avatars/bob.svg" alt="Avatar B"></button>
              <button type="button" data-avatar="/static/avatars/carol.svg"><img src="/static/avatars/carol.svg" alt="Avatar C"></button>
              <button type="button" data-avatar="/static/avatars/dave.svg"><img src="/static/avatars/dave.svg" alt="Avatar D"></button>
              <button type="button" data-avatar="/static/avatars/maya.svg"><img src="/static/avatars/maya.svg" alt="Avatar M"></button>
              <button type="button" data-avatar="/static/avatars/default.svg"><img src="/static/avatars/default.svg" alt="Default"></button>
            </div>
          </div>
          <button type="submit" class="btn-solid">Save</button>
        </form>
      </div>
    </div>"#,
        ic_close = svg_close(),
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
        r#"<div class="container post-detail-wrap" id="post-detail-root" data-post-id="{post_id}">
      <div class="loading-pill">Loading post</div>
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
    let (uname, uavatar) = match user.as_ref() {
        Some(u) => (esc(&u.username), esc(&u.avatar_url)),
        None => (String::new(), String::new()),
    };

    let body = format!(
        r#"
    <div class="container upload-container">
      <form id="upload-form" class="composer-card">
        <div class="composer-header">
          <a href="/" class="composer-cancel">Cancel</a>
          <h1>Create new post</h1>
          <button type="submit" class="btn-text-accent" id="upload-submit">Share</button>
        </div>
        <div class="composer-body">
          <label class="composer-dropzone" id="dropzone">
            <input type="file" id="video-file" name="video" accept="video/mp4,video/webm,video/quicktime,.mp4,.webm,.mov" required>
            <div id="dropzone-placeholder" class="dropzone-inner">
              <svg class="dropzone-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2.5" y="4.5" width="14" height="15" rx="2.5"/><path d="m16.5 9.5 5-3v11l-5-3"/></svg>
              <p class="dropzone-title">Drag videos here</p>
              <span class="btn-solid btn-sm">Select from device</span>
              <span class="muted tiny">MP4, WebM, or MOV up to 25 MB</span>
            </div>
            <video id="upload-preview" class="hidden" controls muted loop playsinline></video>
          </label>
          <div class="composer-side">
            <div class="composer-author">
              <img src="{uavatar}" alt="{uname}" class="avatar-xs">
              <span>{uname}</span>
            </div>
            <textarea id="upload-caption" name="caption" rows="6" maxlength="500" placeholder="Write a caption..." class="composer-textarea"></textarea>
            <div class="composer-meta">
              <span class="muted tiny tabular" id="caption-counter">0/500</span>
            </div>
            <label class="composer-toggle-row">
              <span>Share to Reels</span>
              <input type="checkbox" id="upload-is-reel" name="is_reel" class="toggle-input" checked>
              <span class="toggle-switch"></span>
            </label>
            <div id="upload-error" class="alert-error hidden"></div>
          </div>
        </div>
      </form>
    </div>"#
    );

    page_shell(
        "Create",
        "upload",
        &body,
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
        <button type="button" class="btn-text-accent" id="mark-read-btn">Mark all read</button>
      </div>
      <div id="notifications-list" class="notif-sections">
        <div class="loading-pill">Loading activity</div>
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
    let body = format!(
        r#"
    <div class="auth-split">
      <div class="auth-showcase" aria-hidden="true">
        <div class="phone-frame phone-back">
          <video src="/static/videos/reel_02.mp4" autoplay muted loop playsinline></video>
        </div>
        <div class="phone-frame phone-front">
          <video src="/static/videos/reel_01.mp4" autoplay muted loop playsinline></video>
        </div>
      </div>
      <div class="auth-panel-col">
        <div class="auth-box">
          <div class="brand-link auth-brand">{brand_mark}<span class="brand-wordmark">Rustagram</span></div>
          <form id="login-form" class="auth-form">
            <input type="text" id="login-username" placeholder="Username or email" required autocomplete="username">
            <input type="password" id="login-password" placeholder="Password" required autocomplete="current-password">
            <div id="auth-error" class="alert-error hidden"></div>
            <button type="submit" class="btn-solid btn-block">Log in</button>
          </form>
          <div class="auth-divider"><span>OR</span></div>
          <div class="demo-picker">
            <span class="muted tiny">Demo accounts (password123)</span>
            <div class="demo-chips">
              <button type="button" class="demo-chip" data-fill-user="alice"><img src="/static/avatars/alice.svg" alt="">alice</button>
              <button type="button" class="demo-chip" data-fill-user="bob"><img src="/static/avatars/bob.svg" alt="">bob</button>
              <button type="button" class="demo-chip" data-fill-user="carol"><img src="/static/avatars/carol.svg" alt="">carol</button>
            </div>
          </div>
        </div>
        <div class="auth-box auth-switch">
          <span>Don't have an account?</span> <a href="/signup" class="btn-text-accent">Sign up</a>
        </div>
      </div>
    </div>"#,
        brand_mark = svg_brand_mark(),
    );

    (
        StatusCode::OK,
        page_shell(
            "Log in",
            "login",
            &body,
            "<script>Rustagram.initLoginPage();</script>",
            None,
        ),
    )
        .into_response()
}

pub async fn signup_page(
    State(_state): State<AppState>,
    MaybeUser(user): MaybeUser,
) -> Response {
    if user.is_some() {
        return Redirect::to("/").into_response();
    }
    let body = format!(
        r#"
    <div class="auth-split">
      <div class="auth-panel-col solo">
        <div class="auth-box">
          <div class="brand-link auth-brand">{brand_mark}<span class="brand-wordmark">Rustagram</span></div>
          <p class="auth-subtitle">Sign up to watch and share short vertical videos.</p>
          <form id="signup-form" class="auth-form">
            <input type="text" id="signup-username" placeholder="Username" minlength="3" maxlength="24" required autocomplete="username">
            <input type="email" id="signup-email" placeholder="Email" required autocomplete="email">
            <input type="password" id="signup-password" placeholder="Password (6+ characters)" minlength="6" required autocomplete="new-password">
            <input type="text" id="signup-bio" placeholder="Short bio (optional)" maxlength="160">
            <div id="auth-error" class="alert-error hidden"></div>
            <button type="submit" class="btn-solid btn-block">Sign up</button>
          </form>
        </div>
        <div class="auth-box auth-switch">
          <span>Have an account?</span> <a href="/login" class="btn-text-accent">Log in</a>
        </div>
      </div>
    </div>"#,
        brand_mark = svg_brand_mark(),
    );

    (
        StatusCode::OK,
        page_shell(
            "Sign up",
            "signup",
            &body,
            "<script>Rustagram.initSignupPage();</script>",
            None,
        ),
    )
        .into_response()
}
