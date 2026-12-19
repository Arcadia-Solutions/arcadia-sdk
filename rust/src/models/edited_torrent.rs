use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedTorrent {
    /// in kb/s
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_bitrate: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_bitrate_sampling: Option<models::AudioBitrateSampling>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_channels: Option<models::AudioChannels>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<models::AudioCodec>,
    /// in seconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<i32>,
    pub languages: Vec<models::Language>,
    pub subtitle_languages: Vec<models::Language>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_codec: Option<models::VideoCodec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_resolution: Option<models::VideoResolution>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_resolution_other_x: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_resolution_other_y: Option<i32>,
    pub bonus_points_snatch_cost: i64,
    pub container: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub edition_group_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_text: Option<String>,
    pub extras: Vec<models::Extras>,
    pub features: Vec<models::Features>,
    pub id: i32,
    pub logs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mediainfo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trumpable: Option<String>,
    pub uploaded_as_anonymous: bool,
}
