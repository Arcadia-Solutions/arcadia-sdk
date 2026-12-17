use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum UnauthorizedAccessSortByColumn {
    #[default]
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "missing_permission")]
    MissingPermission,
    #[serde(rename = "username")]
    Username,
    #[serde(rename = "path")]
    Path,
}

impl std::fmt::Display for UnauthorizedAccessSortByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::CreatedAt => "created_at",
            Self::MissingPermission => "missing_permission",
            Self::Username => "username",
            Self::Path => "path",
        })
    }
}
