use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum ArtistRole {
    #[default]
    #[serde(rename = "main")]
    Main,
    #[serde(rename = "guest")]
    Guest,
    #[serde(rename = "producer")]
    Producer,
    #[serde(rename = "director")]
    Director,
    #[serde(rename = "cinematographer")]
    Cinematographer,
    #[serde(rename = "actor")]
    Actor,
    #[serde(rename = "writer")]
    Writer,
    #[serde(rename = "composer")]
    Composer,
    #[serde(rename = "remixer")]
    Remixer,
    #[serde(rename = "conductor")]
    Conductor,
    #[serde(rename = "dj_compiler")]
    DjCompiler,
    #[serde(rename = "arranger")]
    Arranger,
    #[serde(rename = "host")]
    Host,
    #[serde(rename = "author")]
    Author,
    #[serde(rename = "illustrator")]
    Illustrator,
    #[serde(rename = "editor")]
    Editor,
    #[serde(rename = "developer")]
    Developer,
    #[serde(rename = "designer")]
    Designer,
    #[serde(rename = "creator")]
    Creator,
    #[serde(rename = "performer")]
    Performer,
    #[serde(rename = "presenter")]
    Presenter,
    #[serde(rename = "contributor")]
    Contributor,
    #[serde(rename = "narrator")]
    Narrator,
    #[serde(rename = "translator")]
    Translator,
}

impl std::fmt::Display for ArtistRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Main => "main",
            Self::Guest => "guest",
            Self::Producer => "producer",
            Self::Director => "director",
            Self::Cinematographer => "cinematographer",
            Self::Actor => "actor",
            Self::Writer => "writer",
            Self::Composer => "composer",
            Self::Remixer => "remixer",
            Self::Conductor => "conductor",
            Self::DjCompiler => "dj_compiler",
            Self::Arranger => "arranger",
            Self::Host => "host",
            Self::Author => "author",
            Self::Illustrator => "illustrator",
            Self::Editor => "editor",
            Self::Developer => "developer",
            Self::Designer => "designer",
            Self::Creator => "creator",
            Self::Performer => "performer",
            Self::Presenter => "presenter",
            Self::Contributor => "contributor",
            Self::Narrator => "narrator",
            Self::Translator => "translator",
        })
    }
}
