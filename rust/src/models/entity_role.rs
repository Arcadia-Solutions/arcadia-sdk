use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum EntityRole {
    #[default]
    #[serde(rename = "producer")]
    Producer,
    #[serde(rename = "developer")]
    Developer,
    #[serde(rename = "designer")]
    Designer,
    #[serde(rename = "label")]
    Label,
    #[serde(rename = "network")]
    Network,
}

impl std::fmt::Display for EntityRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Producer => "producer",
            Self::Developer => "developer",
            Self::Designer => "designer",
            Self::Label => "label",
            Self::Network => "network",
        })
    }
}
