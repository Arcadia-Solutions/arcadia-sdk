use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestMediaOneOf1 {
    pub audio_bitrate_sampling: Vec<models::AudioBitrateSampling>,
    pub audio_codec: Vec<models::AudioCodec>,
    pub media_kind: MediaKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_log_score: Option<i32>,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum MediaKind {
    #[default]
    #[serde(rename = "music")]
    Music,
}
