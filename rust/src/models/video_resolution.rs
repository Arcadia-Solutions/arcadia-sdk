use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum VideoResolution {
    #[default]
    #[serde(rename = "NTSC")]
    Ntsc,
    #[serde(rename = "PAL")]
    Pal,
    #[serde(rename = "Other")]
    Other,
    #[serde(rename = "360p")]
    Variant360p,
    #[serde(rename = "480p")]
    Variant480p,
    #[serde(rename = "480i")]
    Variant480i,
    #[serde(rename = "576i")]
    Variant576i,
    #[serde(rename = "576p")]
    Variant576p,
    #[serde(rename = "720p")]
    Variant720p,
    #[serde(rename = "1080p")]
    Variant1080p,
    #[serde(rename = "1080i")]
    Variant1080i,
    #[serde(rename = "1440p")]
    Variant1440p,
    #[serde(rename = "2160p")]
    Variant2160p,
    #[serde(rename = "4320p")]
    Variant4320p,
}

impl std::fmt::Display for VideoResolution {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Ntsc => "NTSC",
            Self::Pal => "PAL",
            Self::Other => "Other",
            Self::Variant360p => "360p",
            Self::Variant480p => "480p",
            Self::Variant480i => "480i",
            Self::Variant576i => "576i",
            Self::Variant576p => "576p",
            Self::Variant720p => "720p",
            Self::Variant1080p => "1080p",
            Self::Variant1080i => "1080i",
            Self::Variant1440p => "1440p",
            Self::Variant2160p => "2160p",
            Self::Variant4320p => "4320p",
        })
    }
}
