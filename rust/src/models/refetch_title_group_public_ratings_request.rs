use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RefetchTitleGroupPublicRatingsRequest {
    /// the links of the title group, or of its master group, to refetch the ratings of, the others are ignored
    pub external_links: Vec<String>,
    pub title_group_id: i32,
}
