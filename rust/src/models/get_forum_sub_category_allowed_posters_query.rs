use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetForumSubCategoryAllowedPostersQuery {
    pub forum_sub_category_id: i32,
}
