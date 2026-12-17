use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum TitleGroupCategory {
    #[default]
    #[serde(rename = "Ep")]
    Ep,
    #[serde(rename = "Album")]
    Album,
    #[serde(rename = "Single")]
    Single,
    #[serde(rename = "Soundtrack")]
    Soundtrack,
    #[serde(rename = "Anthology")]
    Anthology,
    #[serde(rename = "Compilation")]
    Compilation,
    #[serde(rename = "Remix")]
    Remix,
    #[serde(rename = "Bootleg")]
    Bootleg,
    #[serde(rename = "Mixtape")]
    Mixtape,
    #[serde(rename = "ConcertRecording")]
    ConcertRecording,
    #[serde(rename = "DjMix")]
    DjMix,
    #[serde(rename = "FeatureFilm")]
    FeatureFilm,
    #[serde(rename = "ShortFilm")]
    ShortFilm,
    #[serde(rename = "Game")]
    Game,
    #[serde(rename = "Program")]
    Program,
    #[serde(rename = "Illustrated")]
    Illustrated,
    #[serde(rename = "Periodical")]
    Periodical,
    #[serde(rename = "Book")]
    Book,
    #[serde(rename = "Article")]
    Article,
    #[serde(rename = "Manual")]
    Manual,
    #[serde(rename = "Other")]
    Other,
}

impl std::fmt::Display for TitleGroupCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Ep => "Ep",
            Self::Album => "Album",
            Self::Single => "Single",
            Self::Soundtrack => "Soundtrack",
            Self::Anthology => "Anthology",
            Self::Compilation => "Compilation",
            Self::Remix => "Remix",
            Self::Bootleg => "Bootleg",
            Self::Mixtape => "Mixtape",
            Self::ConcertRecording => "ConcertRecording",
            Self::DjMix => "DjMix",
            Self::FeatureFilm => "FeatureFilm",
            Self::ShortFilm => "ShortFilm",
            Self::Game => "Game",
            Self::Program => "Program",
            Self::Illustrated => "Illustrated",
            Self::Periodical => "Periodical",
            Self::Book => "Book",
            Self::Article => "Article",
            Self::Manual => "Manual",
            Self::Other => "Other",
        })
    }
}
