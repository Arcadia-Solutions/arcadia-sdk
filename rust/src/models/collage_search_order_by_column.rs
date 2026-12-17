use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum CollageSearchOrderByColumn {
    #[default]
    #[serde(rename = "category")]
    Category,
    #[serde(rename = "name")]
    Name,
    #[serde(rename = "entries_amount")]
    EntriesAmount,
    #[serde(rename = "created_by")]
    CreatedBy,
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "last_entry_at")]
    LastEntryAt,
}

impl std::fmt::Display for CollageSearchOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Category => "category",
            Self::Name => "name",
            Self::EntriesAmount => "entries_amount",
            Self::CreatedBy => "created_by",
            Self::CreatedAt => "created_at",
            Self::LastEntryAt => "last_entry_at",
        })
    }
}
