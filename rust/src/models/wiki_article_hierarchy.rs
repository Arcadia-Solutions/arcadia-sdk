use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WikiArticleHierarchy {
    pub body: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLite,
    pub id: i64,
    pub similar_wiki_articles: Vec<models::SimilarWikiArticle>,
    pub title: String,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_by: models::UserLite,
}
