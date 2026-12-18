use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserSettings {
    pub css_sheet_name: String,
    pub irc_site_embed_enabled: bool,
    pub paranoia_hidden_lists: Vec<models::HideableUserList>,
    pub paranoia_hidden_stats: Vec<models::DisplayableUserStats>,
    pub show_slug_icons: bool,
    pub show_upload_method: bool,
}
