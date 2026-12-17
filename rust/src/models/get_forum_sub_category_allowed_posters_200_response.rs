use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetForumSubCategoryAllowedPosters200Response {
    pub data: Vec<models::UserLiteAvatar>,
    pub side_effects: Vec<models::SideEffect>,
}
