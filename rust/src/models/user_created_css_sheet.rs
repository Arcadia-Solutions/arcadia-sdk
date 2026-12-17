use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedCssSheet {
    pub css: String,
    pub name: String,
    pub preview_image_url: String,
}
