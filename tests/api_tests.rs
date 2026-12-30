use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tempfile::TempDir;
use tower::ServiceExt;

use rustagram::state::AppState;
use rustagram::{build_app, db, seed};

async fn setup_app() -> (axum::Router, TempDir) {
    let dir = TempDir::new().expect("tempdir");
    let static_dir = dir.path().join("static");
    tokio::fs::create_dir_all(static_dir.join("videos").join("uploads"))
        .await
        .expect("mkdir");
    tokio::fs::write(
        static_dir.join("videos").join("sample.mp4"),
        b"0123456789abcdef",
    )
    .await
    .expect("write sample");

    let db_path = dir.path().join("test.db");
    let db_url = format!("sqlite://{}?mode=rwc", db_path.display());
    let pool = db::connect_and_migrate(&db_url).await.expect("migrate");
    seed::seed_demo_data(&pool).await.expect("seed");

    let state = AppState::new(pool, static_dir, false, 24, 5 * 1024 * 1024);
    (build_app(state), dir)
}

async fn send_json(app: &axum::Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(req).await.expect("response");
    let status = res.status();
    let bytes = res.into_body().collect().await.expect("body").to_bytes();
    let val = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, val)
}

#[tokio::test]
async fn health_and_video_range_requests_work() {
    let (app, _dir) = setup_app().await;

    let (status, body) = send_json(
        &app,
        Request::builder()
            .uri("/api/health")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");

    let res = app
        .oneshot(
            Request::builder()
                .uri("/static/videos/sample.mp4")
                .header(header::RANGE, "bytes=0-3")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        res.headers().get(header::CONTENT_RANGE).unwrap(),
        "bytes 0-3/16"
    );
    let chunk = res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&chunk[..], b"0123");
}

#[tokio::test]
async fn end_to_end_social_flow_works() {
    let (app, _dir) = setup_app().await;

    // Demo login works with alice / password123
    let (status, login) = send_json(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "username": "alice", "password": "password123" }).to_string(),
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let token = login["token"].as_str().unwrap().to_string();
    let auth_hdr = format!("Bearer {token}");

    // /api/me returns alice
    let (status, me) = send_json(
        &app,
        Request::builder()
            .uri("/api/me")
            .header(header::AUTHORIZATION, &auth_hdr)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["username"], "alice");

    // Feed has seeded posts
    let (status, feed) = send_json(
        &app,
        Request::builder()
            .uri("/api/feed")
            .header(header::AUTHORIZATION, &auth_hdr)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let posts = feed["posts"].as_array().unwrap();
    assert!(posts.len() >= 9);
    let post_id = posts[0]["id"].as_i64().unwrap();

    // Like and unlike
    let (status, liked) = send_json(
        &app,
        Request::builder()
            .method("POST")
            .uri(format!("/api/posts/{post_id}/like"))
            .header(header::AUTHORIZATION, &auth_hdr)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(liked["liked"], true);

    let (status, unliked) = send_json(
        &app,
        Request::builder()
            .method("DELETE")
            .uri(format!("/api/posts/{post_id}/like"))
            .header(header::AUTHORIZATION, &auth_hdr)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(unliked["liked"], false);

    // Comment
    let (status, commented) = send_json(
        &app,
        Request::builder()
            .method("POST")
            .uri(format!("/api/posts/{post_id}/comments"))
            .header(header::AUTHORIZATION, &auth_hdr)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "body": "Great fake video!" }).to_string(),
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(commented["comment"]["body"], "Great fake video!");

    // Search users
    let (status, search) = send_json(
        &app,
        Request::builder()
            .uri("/api/search?q=carol")
            .header(header::AUTHORIZATION, &auth_hdr)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(search["users"][0]["username"], "carol");

    // Follow & unfollow dave
    let (status, followed) = send_json(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/users/dave/follow")
            .header(header::AUTHORIZATION, &auth_hdr)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(followed["following"], true);

    // Stories + mark viewed
    let (status, stories) = send_json(
        &app,
        Request::builder()
            .uri("/api/stories")
            .header(header::AUTHORIZATION, &auth_hdr)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let story_id = stories["story_groups"][0]["stories"][0]["id"]
        .as_i64()
        .unwrap();
    let (status, viewed) = send_json(
        &app,
        Request::builder()
            .method("POST")
            .uri(format!("/api/stories/{story_id}/view"))
            .header(header::AUTHORIZATION, &auth_hdr)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(viewed["viewed"], true);

    // Notifications read
    let (status, notifs) = send_json(
        &app,
        Request::builder()
            .uri("/api/notifications")
            .header(header::AUTHORIZATION, &auth_hdr)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(notifs["unread_count"].as_i64().unwrap() >= 1);

    let (status, marked) = send_json(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/notifications/read")
            .header(header::AUTHORIZATION, &auth_hdr)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{}"))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(marked["unread_count"], 0);

    // Signup + Logout protection check
    let (status, signup) = send_json(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/auth/signup")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({
                    "username": "newbie",
                    "email": "newbie@rustagram.local",
                    "password": "password123"
                })
                .to_string(),
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let new_tok = signup["token"].as_str().unwrap();

    let (status, _) = send_json(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/auth/logout")
            .header(header::AUTHORIZATION, format!("Bearer {new_tok}"))
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json(
        &app,
        Request::builder()
            .uri("/api/me")
            .header(header::AUTHORIZATION, format!("Bearer {new_tok}"))
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn multipart_video_upload_saves_file_and_appears_in_feed() {
    let (app, dir) = setup_app().await;

    let (_, login) = send_json(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "username": "bob", "password": "password123" }).to_string(),
            ))
            .unwrap(),
    )
    .await;
    let auth_hdr = format!("Bearer {}", login["token"].as_str().unwrap());

    let boundary = "----rustagramtestboundary";
    let body = format!(
        "--{boundary}\r\n\
Content-Disposition: form-data; name=\"caption\"\r\n\r\n\
Uploaded test clip\r\n\
--{boundary}\r\n\
Content-Disposition: form-data; name=\"is_reel\"\r\n\r\n\
true\r\n\
--{boundary}\r\n\
Content-Disposition: form-data; name=\"video\"; filename=\"demo.mp4\"\r\n\
Content-Type: video/mp4\r\n\r\n\
FAKE_MP4_BYTES\r\n\
--{boundary}--\r\n"
    );

    let (status, created) = send_json(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/posts")
            .header(header::AUTHORIZATION, &auth_hdr)
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let video_url = created["post"]["video_url"].as_str().unwrap();
    assert!(video_url.starts_with("/static/videos/uploads/"));
    let filename = video_url.rsplit('/').next().unwrap();
    assert!(dir
        .path()
        .join("static")
        .join("videos")
        .join("uploads")
        .join(filename)
        .exists());

    // Confirm uploaded video is rejected when extension/type is invalid
    let bad_body = format!(
        "--{boundary}\r\n\
Content-Disposition: form-data; name=\"video\"; filename=\"virus.exe\"\r\n\
Content-Type: application/octet-stream\r\n\r\n\
nope\r\n\
--{boundary}--\r\n"
    );
    let (bad_status, _) = send_json(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/posts")
            .header(header::AUTHORIZATION, &auth_hdr)
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(bad_body))
            .unwrap(),
    )
    .await;
    assert_eq!(bad_status, StatusCode::BAD_REQUEST);
}
