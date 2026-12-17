use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum Source {
    #[default]
    #[serde(rename = "CD")]
    Cd,
    #[serde(rename = "Vinyl")]
    Vinyl,
    #[serde(rename = "Web")]
    Web,
    #[serde(rename = "Soundboard")]
    Soundboard,
    #[serde(rename = "SACD")]
    Sacd,
    #[serde(rename = "DAT")]
    Dat,
    #[serde(rename = "Cassette")]
    Cassette,
    #[serde(rename = "Blu-Ray")]
    BluRay,
    #[serde(rename = "LaserDisc")]
    LaserDisc,
    #[serde(rename = "HD-DVD")]
    HdDvd,
    #[serde(rename = "HDTV")]
    Hdtv,
    #[serde(rename = "PDTV")]
    Pdtv,
    #[serde(rename = "TV")]
    Tv,
    #[serde(rename = "VHS")]
    Vhs,
    #[serde(rename = "Mixed")]
    Mixed,
    #[serde(rename = "Physical Book")]
    PhysicalBook,
    #[serde(rename = "DVD")]
    Dvd,
    #[serde(rename = "Unknown")]
    Unknown,
}

impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Cd => "CD",
            Self::Vinyl => "Vinyl",
            Self::Web => "Web",
            Self::Soundboard => "Soundboard",
            Self::Sacd => "SACD",
            Self::Dat => "DAT",
            Self::Cassette => "Cassette",
            Self::BluRay => "Blu-Ray",
            Self::LaserDisc => "LaserDisc",
            Self::HdDvd => "HD-DVD",
            Self::Hdtv => "HDTV",
            Self::Pdtv => "PDTV",
            Self::Tv => "TV",
            Self::Vhs => "VHS",
            Self::Mixed => "Mixed",
            Self::PhysicalBook => "Physical Book",
            Self::Dvd => "DVD",
            Self::Unknown => "Unknown",
        })
    }
}
