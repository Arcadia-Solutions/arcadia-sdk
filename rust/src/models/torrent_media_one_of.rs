use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentMediaOneOf {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_bitrate: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_bitrate_sampling: Option<models::AudioBitrateSampling>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_channels: Option<models::AudioChannels>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<models::AudioCodec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<i32>,
    pub languages: Vec<models::Language>,
    pub media_kind: MediaKind,
    pub subtitle_languages: Vec<models::Language>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_codec: Option<models::VideoCodec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_resolution: Option<models::VideoResolution>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_resolution_other_x: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_resolution_other_y: Option<i32>,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum MediaKind {
    #[default]
    #[serde(rename = "video")]
    Video,
}
