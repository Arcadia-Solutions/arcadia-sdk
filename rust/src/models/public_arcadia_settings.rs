use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PublicArcadiaSettings {
    pub available_shop_items: Vec<models::AvailableShopItem>,
    pub bonus_points_alias: String,
    pub bonus_points_decimal_places: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_footer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_js_code: Option<String>,
    pub display_image_host_drag_and_drop: bool,
    pub displayable_user_stats: Vec<models::DisplayableUserStats>,
    pub displayed_top_bar_stats: Vec<models::DisplayedTopBarStats>,
    pub emails_enabled: bool,
    pub global_download_factor: i32,
    pub global_upload_factor: i32,
    pub irc_enabled: bool,
    pub irc_webchat_default_channels: Vec<String>,
    pub irc_webchat_enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_subtitle: Option<String>,
    pub min_amount_tags_title_group: i32,
    pub open_signups: bool,
    pub rating_icons: Vec<models::RatingIcon>,
    pub reseed_requestable_after_hours: i32,
    /// set when an advent calendar is published and currently running
    #[serde(skip_serializing_if = "Option::is_none")]
    pub running_advent_calendar_button_text: Option<String>,
    pub torrent_request_vote_currencies: Vec<models::TorrentRequestVoteCurrency>,
    pub two_factor_authentication_required: bool,
    pub uploads_disabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uploads_disabled_message: Option<String>,
    pub user_rating_label: String,
}
