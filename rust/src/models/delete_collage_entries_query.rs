use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeleteCollageEntriesQuery {
    pub collage_id: i64,
    pub title_group_id: i32,
}
