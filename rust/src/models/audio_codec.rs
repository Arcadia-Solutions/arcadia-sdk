use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum AudioCodec {
    #[default]
    #[serde(rename = "mp2")]
    Mp2,
    #[serde(rename = "mp3")]
    Mp3,
    #[serde(rename = "aac")]
    Aac,
    #[serde(rename = "ac3")]
    Ac3,
    #[serde(rename = "dts")]
    Dts,
    #[serde(rename = "flac")]
    Flac,
    #[serde(rename = "pcm")]
    Pcm,
    #[serde(rename = "true-hd")]
    TrueHd,
    #[serde(rename = "opus")]
    Opus,
    #[serde(rename = "dsd")]
    Dsd,
    #[serde(rename = "cook")]
    Cook,
    #[serde(rename = "wma")]
    Wma,
}

impl std::fmt::Display for AudioCodec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Mp2 => "mp2",
            Self::Mp3 => "mp3",
            Self::Aac => "aac",
            Self::Ac3 => "ac3",
            Self::Dts => "dts",
            Self::Flac => "flac",
            Self::Pcm => "pcm",
            Self::TrueHd => "true-hd",
            Self::Opus => "opus",
            Self::Dsd => "dsd",
            Self::Cook => "cook",
            Self::Wma => "wma",
        })
    }
}
