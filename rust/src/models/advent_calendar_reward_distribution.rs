use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum AdventCalendarRewardDistribution {
    #[default]
    #[serde(rename = "linear")]
    Linear,
    #[serde(rename = "gaussian")]
    Gaussian,
    #[serde(rename = "logarithmic")]
    Logarithmic,
}

impl std::fmt::Display for AdventCalendarRewardDistribution {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Linear => "linear",
            Self::Gaussian => "gaussian",
            Self::Logarithmic => "logarithmic",
        })
    }
}
