use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserPublic {
    pub id: i64,
    pub username: String,
    pub bio: String,
    pub avatar_url: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MeResponse {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub bio: String,
    pub avatar_url: String,
    pub created_at: String,
    pub followers_count: i64,
    pub following_count: i64,
    pub posts_count: i64,
    pub unread_notifications: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostItem {
    pub id: i64,
    pub user_id: i64,
    pub username: String,
    pub avatar_url: String,
    pub caption: String,
    pub video_url: String,
    pub is_reel: bool,
    pub created_at: String,
    pub likes_count: i64,
    pub comments_count: i64,
    pub liked_by_me: bool,
    pub followed_by_me: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CommentItem {
    pub id: i64,
    pub post_id: i64,
    pub user_id: i64,
    pub username: String,
    pub avatar_url: String,
    pub body: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct StoryItem {
    pub id: i64,
    pub user_id: i64,
    pub username: String,
    pub avatar_url: String,
    pub media_url: String,
    pub created_at: String,
    pub expires_at: String,
    pub viewed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryGroup {
    pub user_id: i64,
    pub username: String,
    pub avatar_url: String,
    pub all_viewed: bool,
    pub stories: Vec<StoryItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileResponse {
    pub user: UserPublic,
    pub followers_count: i64,
    pub following_count: i64,
    pub posts_count: i64,
    pub is_following: bool,
    pub is_self: bool,
    pub posts: Vec<PostItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserSearchResult {
    pub id: i64,
    pub username: String,
    pub bio: String,
    pub avatar_url: String,
    pub followers_count: i64,
    pub is_following: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct NotificationItem {
    pub id: i64,
    pub actor_id: i64,
    pub actor_username: String,
    pub actor_avatar_url: String,
    #[sqlx(rename = "type")]
    #[serde(rename = "type")]
    pub kind: String,
    pub post_id: Option<i64>,
    pub comment_id: Option<i64>,
    pub comment_preview: Option<String>,
    pub read_at: Option<String>,
    pub created_at: String,
}
