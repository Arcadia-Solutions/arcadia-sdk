use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdatedUserPermissions {
    pub permissions: Vec<models::UserPermission>,
}
