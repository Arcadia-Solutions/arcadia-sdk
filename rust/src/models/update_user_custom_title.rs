use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdateUserCustomTitle {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
}
