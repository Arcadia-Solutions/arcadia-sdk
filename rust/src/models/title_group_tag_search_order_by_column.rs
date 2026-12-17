use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum TitleGroupTagSearchOrderByColumn {
    #[default]
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "uses")]
    Uses,
    #[serde(rename = "name")]
    Name,
    #[serde(rename = "created_by")]
    CreatedBy,
    #[serde(rename = "deleted_at")]
    DeletedAt,
    #[serde(rename = "deleted_by")]
    DeletedBy,
}

impl std::fmt::Display for TitleGroupTagSearchOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::CreatedAt => "created_at",
            Self::Uses => "uses",
            Self::Name => "name",
            Self::CreatedBy => "created_by",
            Self::DeletedAt => "deleted_at",
            Self::DeletedBy => "deleted_by",
        })
    }
}
