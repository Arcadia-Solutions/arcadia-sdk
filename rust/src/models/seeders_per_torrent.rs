use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum SeedersPerTorrent {
    #[default]
    #[serde(rename = "current")]
    Current,
    #[serde(rename = "1")]
    Variant1,
    #[serde(rename = "2")]
    Variant2,
    #[serde(rename = "3")]
    Variant3,
    #[serde(rename = "4")]
    Variant4,
    #[serde(rename = "5")]
    Variant5,
    #[serde(rename = "10")]
    Variant10,
    #[serde(rename = "15")]
    Variant15,
    #[serde(rename = "20")]
    Variant20,
    #[serde(rename = "25")]
    Variant25,
    #[serde(rename = "50")]
    Variant50,
    #[serde(rename = "100")]
    Variant100,
    #[serde(rename = "10_percent")]
    Variant10Percent,
    #[serde(rename = "25_percent")]
    Variant25Percent,
    #[serde(rename = "50_percent")]
    Variant50Percent,
    #[serde(rename = "75_percent")]
    Variant75Percent,
    #[serde(rename = "100_percent")]
    Variant100Percent,
    #[serde(rename = "150_percent")]
    Variant150Percent,
    #[serde(rename = "200_percent")]
    Variant200Percent,
    #[serde(rename = "300_percent")]
    Variant300Percent,
    #[serde(rename = "500_percent")]
    Variant500Percent,
}

impl std::fmt::Display for SeedersPerTorrent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Current => "current",
            Self::Variant1 => "1",
            Self::Variant2 => "2",
            Self::Variant3 => "3",
            Self::Variant4 => "4",
            Self::Variant5 => "5",
            Self::Variant10 => "10",
            Self::Variant15 => "15",
            Self::Variant20 => "20",
            Self::Variant25 => "25",
            Self::Variant50 => "50",
            Self::Variant100 => "100",
            Self::Variant10Percent => "10_percent",
            Self::Variant25Percent => "25_percent",
            Self::Variant50Percent => "50_percent",
            Self::Variant75Percent => "75_percent",
            Self::Variant100Percent => "100_percent",
            Self::Variant150Percent => "150_percent",
            Self::Variant200Percent => "200_percent",
            Self::Variant300Percent => "300_percent",
            Self::Variant500Percent => "500_percent",
        })
    }
}
