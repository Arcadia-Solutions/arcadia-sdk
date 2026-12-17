use crate::models;
use serde::{Deserialize, Serialize};

/// podcasts and audiobooks
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentMediaOneOf2 {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_bitrate: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_bitrate_sampling: Option<models::AudioBitrateSampling>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<models::AudioCodec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<i32>,
    pub languages: Vec<models::Language>,
    pub media_kind: MediaKind,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum MediaKind {
    #[default]
    #[serde(rename = "spoken_audio")]
    SpokenAudio,
}
