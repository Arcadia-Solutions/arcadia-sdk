use serde::{Deserialize, Serialize};

/// The groups of endpoints an API key can be allowed to reach.
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum ApiKeyScope {
    #[default]
    #[serde(rename = "user")]
    User,
    #[serde(rename = "torrents")]
    Torrents,
    #[serde(rename = "requests")]
    Requests,
    #[serde(rename = "forum")]
    Forum,
    #[serde(rename = "wiki")]
    Wiki,
}

impl std::fmt::Display for ApiKeyScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::User => "user",
            Self::Torrents => "torrents",
            Self::Requests => "requests",
            Self::Forum => "forum",
            Self::Wiki => "wiki",
        })
    }
}
