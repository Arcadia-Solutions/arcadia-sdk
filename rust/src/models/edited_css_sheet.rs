use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedCssSheet {
    pub css: String,
    pub name: String,
    pub old_name: String,
    pub preview_image_url: String,
}
