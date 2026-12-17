use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedWikiArticle {
    pub body: String,
    pub id: i64,
    pub title: String,
}
