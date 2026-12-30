use chrono::{Duration, Utc};
use sqlx::SqlitePool;

use crate::auth::hash_password;
use crate::error::AppResult;

pub const DEMO_PASSWORD: &str = "password123";

/// Idempotent demo seed: creates alice, bob, carol, dave, maya (all password `password123`),
/// fake video posts, reels, active stories, follows, likes, comments, and notifications.
pub async fn seed_demo_data(pool: &SqlitePool) -> AppResult<bool> {
    let existing_users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    if existing_users > 0 {
        tracing::info!("Seed skipped: database already has {existing_users} users.");
        return Ok(false);
    }

    let password_hash = hash_password(DEMO_PASSWORD)?;

    let alice_id = insert_user(
        pool,
        "alice",
        "alice@rustagram.local",
        &password_hash,
        "Building Rust web apps & filming golden hour sunsets.",
        "/static/avatars/alice.svg",
    )
    .await?;
    let bob_id = insert_user(
        pool,
        "bob",
        "bob@rustagram.local",
        &password_hash,
        "Coffee, ocean loops, and clean vertical reels.",
        "/static/avatars/bob.svg",
    )
    .await?;
    let carol_id = insert_user(
        pool,
        "carol",
        "carol@rustagram.local",
        &password_hash,
        "Motion designer testing vertical video grids.",
        "/static/avatars/carol.svg",
    )
    .await?;
    let dave_id = insert_user(
        pool,
        "dave",
        "dave@rustagram.local",
        &password_hash,
        "Explorer account for discovering trending Rust reels.",
        "/static/avatars/dave.svg",
    )
    .await?;
    let maya_id = insert_user(
        pool,
        "maya",
        "maya@rustagram.local",
        &password_hash,
        "Clean-room UI fan & mobile video enthusiast.",
        "/static/avatars/maya.svg",
    )
    .await?;

    // Follows (alice follows bob & carol so her home feed has followed + suggested posts)
    let follow_pairs = [
        (alice_id, bob_id),
        (alice_id, carol_id),
        (bob_id, alice_id),
        (bob_id, carol_id),
        (carol_id, alice_id),
        (carol_id, dave_id),
        (dave_id, alice_id),
        (dave_id, maya_id),
        (maya_id, bob_id),
        (maya_id, carol_id),
    ];
    for (follower, following) in follow_pairs {
        sqlx::query("INSERT OR IGNORE INTO follows (follower_id, following_id) VALUES (?, ?)")
            .bind(follower)
            .bind(following)
            .execute(pool)
            .await?;
    }

    let now = Utc::now();
    let ts = |mins_ago: i64| {
        (now - Duration::minutes(mins_ago))
            .format("%Y-%m-%dT%H:%M:%SZ")
            .to_string()
    };

    // Feed posts + Reels (royalty-free vertical stock MP4s normalized locally)
    let p1 = insert_post(
        pool,
        alice_id,
        "Golden hour through the palm trees. Nowhere else I'd rather be. #sunset #palms",
        "/static/videos/reel_01.mp4",
        true,
        &ts(240),
    )
    .await?;
    let p2 = insert_post(
        pool,
        bob_id,
        "Turquoise waves rolling in from above. #ocean #aerial",
        "/static/videos/reel_02.mp4",
        true,
        &ts(200),
    )
    .await?;
    let p3 = insert_post(
        pool,
        carol_id,
        "Tree branches swaying in the afternoon breeze. #nature #calm",
        "/static/videos/reel_03.mp4",
        true,
        &ts(170),
    )
    .await?;
    let p4 = insert_post(
        pool,
        bob_id,
        "Quiet morning out on the wooden pier. #calm #morning",
        "/static/videos/post_01.mp4",
        false,
        &ts(140),
    )
    .await?;
    let p5 = insert_post(
        pool,
        carol_id,
        "Soft pink blossoms drifting in the wind. #spring #flowers",
        "/static/videos/post_02.mp4",
        false,
        &ts(115),
    )
    .await?;
    let p6 = insert_post(
        pool,
        dave_id,
        "Gliding over green hills and mangrove waters. #nature #travel",
        "/static/videos/reel_04.mp4",
        true,
        &ts(95),
    )
    .await?;
    let p7 = insert_post(
        pool,
        maya_id,
        "Chasing the last light along the shoreline. #beach #goldenhour",
        "/static/videos/reel_05.mp4",
        true,
        &ts(70),
    )
    .await?;
    let p8 = insert_post(
        pool,
        alice_id,
        "Could listen to these waves all afternoon. #coast #slowliving",
        "/static/videos/post_03.mp4",
        false,
        &ts(45),
    )
    .await?;
    let p9 = insert_post(
        pool,
        dave_id,
        "Yellow and white blooms catching the light. #garden #explore",
        "/static/videos/reel_06.mp4",
        true,
        &ts(20),
    )
    .await?;

    // Active stories (expire in 24h)
    let expires = (now + Duration::hours(24))
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string();
    let _s1 = insert_story(
        pool,
        alice_id,
        "/static/videos/story_01.mp4",
        &ts(60),
        &expires,
    )
    .await?;
    let _s2 = insert_story(
        pool,
        bob_id,
        "/static/videos/story_02.mp4",
        &ts(40),
        &expires,
    )
    .await?;
    let _s3 = insert_story(
        pool,
        carol_id,
        "/static/videos/story_03.mp4",
        &ts(15),
        &expires,
    )
    .await?;

    // Likes
    let likes = [
        (bob_id, p1),
        (carol_id, p1),
        (dave_id, p1),
        (alice_id, p2),
        (carol_id, p2),
        (alice_id, p3),
        (bob_id, p3),
        (maya_id, p3),
        (alice_id, p4),
        (dave_id, p5),
        (maya_id, p6),
        (alice_id, p6),
        (bob_id, p7),
        (bob_id, p8),
        (carol_id, p8),
        (alice_id, p9),
        (maya_id, p9),
    ];
    for (uid, pid) in likes {
        sqlx::query("INSERT OR IGNORE INTO likes (user_id, post_id) VALUES (?, ?)")
            .bind(uid)
            .bind(pid)
            .execute(pool)
            .await?;
    }

    // Comments
    let c1 = insert_comment(pool, bob_id, p1, "That sunset light is unreal.").await?;
    let _c2 = insert_comment(pool, carol_id, p1, "Clean vertical framing.").await?;
    let c3 = insert_comment(pool, alice_id, p2, "The water color from up there!").await?;
    let _c4 = insert_comment(pool, dave_id, p4, "Pure calm vibes.").await?;
    let _c5 = insert_comment(pool, maya_id, p5, "Love the reflection shot.").await?;
    let _c6 = insert_comment(pool, carol_id, p8, "Reminds me of summer.").await?;

    // Notifications for alice so she sees activity immediately on login
    sqlx::query(
        "INSERT INTO notifications (user_id, actor_id, type, post_id, comment_id) VALUES (?, ?, 'like', ?, NULL)",
    )
    .bind(alice_id)
    .bind(bob_id)
    .bind(p1)
    .execute(pool)
    .await?;

    sqlx::query(
        "INSERT INTO notifications (user_id, actor_id, type, post_id, comment_id) VALUES (?, ?, 'comment', ?, ?)",
    )
    .bind(alice_id)
    .bind(bob_id)
    .bind(p1)
    .bind(c1)
    .execute(pool)
    .await?;

    sqlx::query(
        "INSERT INTO notifications (user_id, actor_id, type, post_id, comment_id) VALUES (?, ?, 'follow', NULL, NULL)",
    )
    .bind(alice_id)
    .bind(carol_id)
    .execute(pool)
    .await?;

    // Notification for bob
    sqlx::query(
        "INSERT INTO notifications (user_id, actor_id, type, post_id, comment_id) VALUES (?, ?, 'comment', ?, ?)",
    )
    .bind(bob_id)
    .bind(alice_id)
    .bind(p2)
    .bind(c3)
    .execute(pool)
    .await?;

    tracing::info!("Seeded 5 demo users (alice/bob/carol/dave/maya), 9 posts/reels, 3 stories.");
    Ok(true)
}

async fn insert_user(
    pool: &SqlitePool,
    username: &str,
    email: &str,
    password_hash: &str,
    bio: &str,
    avatar_url: &str,
) -> AppResult<i64> {
    let id = sqlx::query_scalar(
        "INSERT INTO users (username, email, password_hash, bio, avatar_url) VALUES (?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(username)
    .bind(email)
    .bind(password_hash)
    .bind(bio)
    .bind(avatar_url)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

async fn insert_post(
    pool: &SqlitePool,
    user_id: i64,
    caption: &str,
    video_url: &str,
    is_reel: bool,
    created_at: &str,
) -> AppResult<i64> {
    let id = sqlx::query_scalar(
        "INSERT INTO posts (user_id, caption, video_url, is_reel, created_at) VALUES (?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(user_id)
    .bind(caption)
    .bind(video_url)
    .bind(if is_reel { 1 } else { 0 })
    .bind(created_at)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

async fn insert_story(
    pool: &SqlitePool,
    user_id: i64,
    media_url: &str,
    created_at: &str,
    expires_at: &str,
) -> AppResult<i64> {
    let id = sqlx::query_scalar(
        "INSERT INTO stories (user_id, media_url, created_at, expires_at) VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind(user_id)
    .bind(media_url)
    .bind(created_at)
    .bind(expires_at)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

async fn insert_comment(
    pool: &SqlitePool,
    user_id: i64,
    post_id: i64,
    body: &str,
) -> AppResult<i64> {
    let id = sqlx::query_scalar(
        "INSERT INTO comments (user_id, post_id, body) VALUES (?, ?, ?) RETURNING id",
    )
    .bind(user_id)
    .bind(post_id)
    .bind(body)
    .fetch_one(pool)
    .await?;
    Ok(id)
}
