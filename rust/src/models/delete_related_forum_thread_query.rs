use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeleteRelatedForumThreadQuery {
    pub forum_thread_id: i64,
    pub item_id: i64,
    pub item_type: models::SiteHighlightItemType,
}
