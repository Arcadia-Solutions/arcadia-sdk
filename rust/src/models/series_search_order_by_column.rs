use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum SeriesSearchOrderByColumn {
    #[default]
    #[serde(rename = "name")]
    Name,
    #[serde(rename = "title_groups_amount")]
    TitleGroupsAmount,
}

impl std::fmt::Display for SeriesSearchOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Name => "name",
            Self::TitleGroupsAmount => "title_groups_amount",
        })
    }
}
