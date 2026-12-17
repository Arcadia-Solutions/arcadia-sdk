use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumOverview {
    pub forum_categories: Vec<models::ForumCategoryHierarchy>,
    pub latest_posts_in_threads: Vec<models::ForumSearchResult>,
}
