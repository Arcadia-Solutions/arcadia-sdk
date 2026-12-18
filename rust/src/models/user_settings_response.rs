use crate::models;
use serde::{Deserialize, Serialize};

/// The settings of a user, with the additional information that is only read, never written with the settings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserSettingsResponse {
    pub css_sheet_name: String,
    pub irc_site_embed_enabled: bool,
    pub paranoia_hidden_lists: Vec<models::HideableUserList>,
    pub paranoia_hidden_stats: Vec<models::DisplayableUserStats>,
    pub show_slug_icons: bool,
    pub show_upload_method: bool,
    /// Amount of torrents the user uploaded anonymously. The anonymity of the uploaded torrents is changed with the dedicated endpoint.
    pub anonymous_uploaded_torrents: i64,
    /// Amount of torrents the user uploaded without being anonymous.
    pub non_anonymous_uploaded_torrents: i64,
}
