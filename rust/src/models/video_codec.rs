use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum VideoCodec {
    #[default]
    #[serde(rename = "mpeg1")]
    Mpeg1,
    #[serde(rename = "mpeg2")]
    Mpeg2,
    #[serde(rename = "XviD")]
    XviD,
    #[serde(rename = "DivX")]
    DivX,
    #[serde(rename = "h264")]
    H264,
    #[serde(rename = "h265")]
    H265,
    #[serde(rename = "vc-1")]
    Vc1,
    #[serde(rename = "vp9")]
    Vp9,
    #[serde(rename = "av1")]
    Av1,
    #[serde(rename = "BD50")]
    Bd50,
    #[serde(rename = "UHD100")]
    Uhd100,
    #[serde(rename = "DVD5")]
    Dvd5,
    #[serde(rename = "DVD9")]
    Dvd9,
    #[serde(rename = "VP6")]
    Vp6,
    #[serde(rename = "RV40")]
    Rv40,
    #[serde(rename = "WMV2")]
    Wmv2,
    #[serde(rename = "WMV1")]
    Wmv1,
}

impl std::fmt::Display for VideoCodec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Mpeg1 => "mpeg1",
            Self::Mpeg2 => "mpeg2",
            Self::XviD => "XviD",
            Self::DivX => "DivX",
            Self::H264 => "h264",
            Self::H265 => "h265",
            Self::Vc1 => "vc-1",
            Self::Vp9 => "vp9",
            Self::Av1 => "av1",
            Self::Bd50 => "BD50",
            Self::Uhd100 => "UHD100",
            Self::Dvd5 => "DVD5",
            Self::Dvd9 => "DVD9",
            Self::Vp6 => "VP6",
            Self::Rv40 => "RV40",
            Self::Wmv2 => "WMV2",
            Self::Wmv1 => "WMV1",
        })
    }
}
