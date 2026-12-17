use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum AudioBitrateSampling {
    #[default]
    #[serde(rename = "64")]
    Variant64,
    #[serde(rename = "128")]
    Variant128,
    #[serde(rename = "192")]
    Variant192,
    #[serde(rename = "256")]
    Variant256,
    #[serde(rename = "320")]
    Variant320,
    #[serde(rename = "APS (VBR)")]
    ApsLeftParenthesisVbrRightParenthesis,
    #[serde(rename = "V2 (VBR)")]
    V2LeftParenthesisVbrRightParenthesis,
    #[serde(rename = "V1 (VBR)")]
    V1LeftParenthesisVbrRightParenthesis,
    #[serde(rename = "APX (VBR)")]
    ApxLeftParenthesisVbrRightParenthesis,
    #[serde(rename = "V0 (VBR)")]
    V0LeftParenthesisVbrRightParenthesis,
    #[serde(rename = "Lossless")]
    Lossless,
    #[serde(rename = "24bit Lossless")]
    Variant24bitLossless,
    #[serde(rename = "DSD64")]
    Dsd64,
    #[serde(rename = "DSD128")]
    Dsd128,
    #[serde(rename = "DSD256")]
    Dsd256,
    #[serde(rename = "DSD512")]
    Dsd512,
    #[serde(rename = "Other")]
    Other,
}

impl std::fmt::Display for AudioBitrateSampling {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Variant64 => "64",
            Self::Variant128 => "128",
            Self::Variant192 => "192",
            Self::Variant256 => "256",
            Self::Variant320 => "320",
            Self::ApsLeftParenthesisVbrRightParenthesis => "APS (VBR)",
            Self::V2LeftParenthesisVbrRightParenthesis => "V2 (VBR)",
            Self::V1LeftParenthesisVbrRightParenthesis => "V1 (VBR)",
            Self::ApxLeftParenthesisVbrRightParenthesis => "APX (VBR)",
            Self::V0LeftParenthesisVbrRightParenthesis => "V0 (VBR)",
            Self::Lossless => "Lossless",
            Self::Variant24bitLossless => "24bit Lossless",
            Self::Dsd64 => "DSD64",
            Self::Dsd128 => "DSD128",
            Self::Dsd256 => "DSD256",
            Self::Dsd512 => "DSD512",
            Self::Other => "Other",
        })
    }
}
