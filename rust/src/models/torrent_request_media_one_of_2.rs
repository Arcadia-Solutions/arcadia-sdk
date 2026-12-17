use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestMediaOneOf2 {
    pub audio_bitrate_sampling: Vec<models::AudioBitrateSampling>,
    pub audio_codec: Vec<models::AudioCodec>,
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
