use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomePage {
    pub latest_posts_in_threads: Vec<models::ForumSearchResult>,
    pub latest_title_group_comments: Vec<models::TitleGroupCommentSearchResult>,
    pub latest_title_group_ratings: Vec<models::TitleGroupRatingWithTitleGroup>,
    pub latest_uploads: Vec<models::TitleGroupHierarchyLite>,
    pub recent_announcements: Vec<models::ForumPostAndThreadName>,
    pub site_highlights: Vec<models::SiteHighlightForHome>,
    pub stats: models::HomeStats,
}
