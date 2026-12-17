use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum ContentType {
    #[default]
    #[serde(rename = "movie")]
    Movie,
    #[serde(rename = "video")]
    Video,
    #[serde(rename = "tv_show")]
    TvShow,
    #[serde(rename = "music")]
    Music,
    #[serde(rename = "podcast")]
    Podcast,
    #[serde(rename = "software")]
    Software,
    #[serde(rename = "book")]
    Book,
    #[serde(rename = "live_performance")]
    LivePerformance,
    #[serde(rename = "collection")]
    Collection,
}

impl std::fmt::Display for ContentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Movie => "movie",
            Self::Video => "video",
            Self::TvShow => "tv_show",
            Self::Music => "music",
            Self::Podcast => "podcast",
            Self::Software => "software",
            Self::Book => "book",
            Self::LivePerformance => "live_performance",
            Self::Collection => "collection",
        })
    }
}
