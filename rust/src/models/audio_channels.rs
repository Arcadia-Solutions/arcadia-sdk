use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum AudioChannels {
    #[default]
    #[serde(rename = "1.0")]
    Variant10,
    #[serde(rename = "2.0")]
    Variant20,
    #[serde(rename = "2.1")]
    Variant21,
    #[serde(rename = "5.0")]
    Variant50,
    #[serde(rename = "5.1")]
    Variant51,
    #[serde(rename = "7.1")]
    Variant71,
}

impl std::fmt::Display for AudioChannels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Variant10 => "1.0",
            Self::Variant20 => "2.0",
            Self::Variant21 => "2.1",
            Self::Variant50 => "5.0",
            Self::Variant51 => "5.1",
            Self::Variant71 => "7.1",
        })
    }
}
