use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedArtist {
    pub aliases: Vec<String>,
    pub description: String,
    pub external_links: Vec<String>,
    pub id: i64,
    pub name: String,
    pub pictures: Vec<String>,
}
