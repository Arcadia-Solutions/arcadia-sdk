use crate::models;
use serde::{Deserialize, Serialize};

/// The columns of the media attributes, as sent by the client
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentMediaAttributes {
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
}
