use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SimilarWikiArticlesLink {
    pub wiki_article_id_1: i64,
    pub wiki_article_id_2: i64,
}
