use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum TitleGroupRatingSearchOrderByColumn {
    #[default]
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "rating")]
    Rating,
}

impl std::fmt::Display for TitleGroupRatingSearchOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::CreatedAt => "created_at",
            Self::Rating => "rating",
        })
    }
}
