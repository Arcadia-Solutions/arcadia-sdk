use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UploadInformation {
    pub allow_uploader_set_torrent_bonus_points_cost: bool,
    pub announce_url: String,
    pub bonus_points_given_on_upload: i64,
    pub default_torrent_bonus_points_cost: i64,
    /// External sources available on this instance, built in ones and the ones provided by plugins.
    pub external_sources: Vec<models::ExternalSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upload_page_top_text: Option<String>,
}
