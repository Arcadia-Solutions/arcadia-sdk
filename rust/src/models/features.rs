use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum Features {
    #[default]
    #[serde(rename = "HDR")]
    Hdr,
    #[serde(rename = "HDR 10")]
    Hdr10,
    #[serde(rename = "HDR 10+")]
    Hdr10Plus,
    #[serde(rename = "DV")]
    Dv,
    #[serde(rename = "Commentary")]
    Commentary,
    #[serde(rename = "Remux")]
    Remux,
    #[serde(rename = "3D")]
    Variant3D,
    #[serde(rename = "OCR")]
    Ocr,
    #[serde(rename = "Cue")]
    Cue,
}

impl std::fmt::Display for Features {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Hdr => "HDR",
            Self::Hdr10 => "HDR 10",
            Self::Hdr10Plus => "HDR 10+",
            Self::Dv => "DV",
            Self::Commentary => "Commentary",
            Self::Remux => "Remux",
            Self::Variant3D => "3D",
            Self::Ocr => "OCR",
            Self::Cue => "Cue",
        })
    }
}
