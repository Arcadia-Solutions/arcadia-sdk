use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum BookFormat {
    #[default]
    #[serde(rename = "ebook")]
    Ebook,
    #[serde(rename = "audiobook")]
    Audiobook,
}

impl std::fmt::Display for BookFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Ebook => "ebook",
            Self::Audiobook => "audiobook",
        })
    }
}
