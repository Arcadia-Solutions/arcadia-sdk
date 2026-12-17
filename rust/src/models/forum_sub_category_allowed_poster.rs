use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumSubCategoryAllowedPoster {
    pub forum_sub_category_id: i32,
    pub user_id: i32,
}
