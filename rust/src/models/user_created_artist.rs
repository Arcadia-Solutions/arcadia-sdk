use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedArtist {
    pub aliases: Vec<String>,
    pub description: String,
    pub external_links: Vec<String>,
    pub name: String,
    pub pictures: Vec<String>,
}
