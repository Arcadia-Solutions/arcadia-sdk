use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum ForumStatsMetric {
    #[default]
    #[serde(rename = "threads")]
    Threads,
    #[serde(rename = "posts")]
    Posts,
}

impl std::fmt::Display for ForumStatsMetric {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Threads => "threads",
            Self::Posts => "posts",
        })
    }
}
