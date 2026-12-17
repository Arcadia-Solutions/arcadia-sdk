use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserBadgeListItemOneOf {
    pub id: i32,
    pub is_secret: bool,
}
