use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MergeTitleGroupTagsRequest {
    /// the tag that is merged away: its title groups and its names go to the target tag, and it ends up soft deleted
    pub source_tag_id: i32,
    pub target_tag_id: i32,
}
