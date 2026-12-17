use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum Extras {
    #[default]
    #[serde(rename = "booklet")]
    Booklet,
    #[serde(rename = "manual")]
    Manual,
    #[serde(rename = "behind_the_scenes")]
    BehindTheScenes,
    #[serde(rename = "deleted_scenes")]
    DeletedScenes,
    #[serde(rename = "featurette")]
    Featurette,
    #[serde(rename = "trailer")]
    Trailer,
    #[serde(rename = "other")]
    Other,
}

impl std::fmt::Display for Extras {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Booklet => "booklet",
            Self::Manual => "manual",
            Self::BehindTheScenes => "behind_the_scenes",
            Self::DeletedScenes => "deleted_scenes",
            Self::Featurette => "featurette",
            Self::Trailer => "trailer",
            Self::Other => "other",
        })
    }
}
