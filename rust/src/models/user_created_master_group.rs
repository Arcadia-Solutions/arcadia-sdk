use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedMasterGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
