use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum SiteHighlightItemType {
    #[default]
    #[serde(rename = "title_group")]
    TitleGroup,
    #[serde(rename = "series")]
    Series,
    #[serde(rename = "artist")]
    Artist,
}

impl std::fmt::Display for SiteHighlightItemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TitleGroup => "title_group",
            Self::Series => "series",
            Self::Artist => "artist",
        })
    }
}
