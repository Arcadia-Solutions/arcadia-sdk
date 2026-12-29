use serde::{Deserialize, Serialize};

/// A text to show to the user. Any handler can send one by inserting it in the extensions of its response.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SideEffectOneOf1 {
    pub message: String,
    pub r#type: Type,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum Type {
    #[default]
    #[serde(rename = "custom_message")]
    CustomMessage,
}
