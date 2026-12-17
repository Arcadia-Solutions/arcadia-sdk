use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum UserEditChangeLogSortByColumn {
    #[default]
    #[serde(rename = "edited_at")]
    EditedAt,
    #[serde(rename = "edited_by")]
    EditedBy,
    #[serde(rename = "item_type")]
    ItemType,
}

impl std::fmt::Display for UserEditChangeLogSortByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::EditedAt => "edited_at",
            Self::EditedBy => "edited_by",
            Self::ItemType => "item_type",
        })
    }
}
