use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ArcadiaSettings {
    pub allow_uploader_set_torrent_bonus_points_cost: bool,
    pub approved_image_hosts: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automated_message_on_signup: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automated_message_on_signup_conversation_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automated_message_on_signup_locked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automated_message_on_signup_sender_id: Option<i32>,
    /// Appended to the message automatically sent to an uploader when their torrent is marked as trumpable after upload. Leave empty to send the notification without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automated_message_on_torrent_marked_trumpable: Option<String>,
    pub available_shop_items: Vec<models::AvailableShopItem>,
    pub bonus_points_alias: String,
    pub bonus_points_decimal_places: i32,
    pub bonus_points_given_on_upload: i64,
    pub bonus_points_per_endpoint: Vec<models::BonusPointsEndpoint>,
    /// When disabled, a user who already has activity on a torrent is never charged its bonus points snatch cost again when snatching it anew.
    pub charge_bonus_points_on_resnatch: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_footer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_js_code: Option<String>,
    pub default_css_sheet_name: String,
    pub default_torrent_bonus_points_cost: i64,
    pub default_user_bonus_points_on_registration: i64,
    pub default_user_downloaded_on_registration: i64,
    pub default_user_freeleech_tokens_on_registration: i32,
    pub default_user_uploaded_on_registration: i64,
    pub display_image_host_drag_and_drop: bool,
    pub displayable_user_stats: Vec<models::DisplayableUserStats>,
    pub displayed_top_bar_stats: Vec<models::DisplayedTopBarStats>,
    pub global_download_factor: i32,
    /// Site-wide factor (percentage, 100 = unchanged) applied to the bonus points a snatcher is charged when snatching a torrent.
    pub global_snatch_bonus_points_cost_factor: i32,
    /// Site-wide factor (percentage, 100 = unchanged) applied to the bonus points the uploader or current seeders receive when a torrent is snatched.
    pub global_snatch_bonus_points_reward_factor: i32,
    pub global_upload_factor: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inactive_user_ban_after_days: Option<i32>,
    pub invitation_expiration_days: i32,
    pub irc_webchat_default_channels: Vec<String>,
    pub irc_webchat_enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_subtitle: Option<String>,
    pub min_amount_tags_title_group: i32,
    pub open_signups: bool,
    pub rating_icons: Vec<models::RatingIcon>,
    pub reseed_requestable_after_hours: i32,
    /// When enabled, a torrent seeded from several clients by the same user is rewarded once per client instead of once per torrent.
    pub reward_bonus_points_per_seeding_client: bool,
    pub shop_freeleech_token_base_price: i64,
    pub shop_freeleech_token_discount_tiers: Vec<models::FreeleechTokenDiscountTier>,
    pub shop_upload_base_price_per_gb: i64,
    pub shop_upload_discount_tiers: Vec<models::UploadDiscountTier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snatched_torrent_bonus_points_transferred_to:
        Option<models::SnatchedTorrentBonusPointsTransferredTo>,
    /// When enabled, a user can only rate a title group after snatching or seeding one of its torrents.
    pub title_group_rating_requires_snatch_or_seeding: bool,
    pub torrent_bonus_points_cost_max: i64,
    pub torrent_bonus_points_cost_min: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_max_release_date_allowed: Option<String>,
    pub torrent_request_vote_currencies: Vec<models::TorrentRequestVoteCurrency>,
    /// When enabled, users without two factor authentication are sent to its setup page until they enable it, and cannot disable it anymore.
    pub two_factor_authentication_required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upload_page_top_text: Option<String>,
    /// When enabled, creating new title groups, edition groups and torrents is rejected.
    pub uploads_disabled: bool,
    /// Shown on the upload page while uploads are disabled. Leave empty to show a generic notice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uploads_disabled_message: Option<String>,
    pub user_class_name_on_signup: String,
    /// Shown before the user rating of a title group in the torrent search, e.g. \"ACV: 47%\".
    pub user_rating_label: String,
}
