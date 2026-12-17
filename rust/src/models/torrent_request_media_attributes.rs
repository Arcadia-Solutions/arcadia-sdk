use crate::models;
use serde::{Deserialize, Serialize};

/// The columns of the media attributes, as sent by the client
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestMediaAttributes {
    pub audio_bitrate_sampling: Vec<models::AudioBitrateSampling>,
    pub audio_channels: Vec<models::AudioChannels>,
    pub audio_codec: Vec<models::AudioCodec>,
    pub languages: Vec<models::Language>,
    pub subtitle_languages: Vec<models::Language>,
    pub video_codec: Vec<models::VideoCodec>,
    pub video_resolution: Vec<models::VideoResolution>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_resolution_other_x: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_resolution_other_y: Option<i32>,
}
