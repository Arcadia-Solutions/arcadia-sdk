use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumStatsResponse {
    pub average_post_length: f64,
    pub average_posts_per_thread: f64,
    pub data: Vec<models::ForumStatsDataPoint>,
    pub total_content_length: i64,
    pub total_posts_created: i64,
    pub total_threads_created: i64,
    pub unique_posters: i64,
    pub unique_thread_creators: i64,
}
