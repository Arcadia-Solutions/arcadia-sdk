use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SimilarWikiArticle {
    pub id: i64,
    pub title: String,
}
