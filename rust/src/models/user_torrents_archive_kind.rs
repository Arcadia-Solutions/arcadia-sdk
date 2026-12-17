use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum UserTorrentsArchiveKind {
    #[default]
    #[serde(rename = "uploaded")]
    Uploaded,
    #[serde(rename = "snatched")]
    Snatched,
}

impl std::fmt::Display for UserTorrentsArchiveKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Uploaded => "uploaded",
            Self::Snatched => "snatched",
        })
    }
}
