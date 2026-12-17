use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ArtistLite {
    pub aliases: Vec<String>,
    pub id: i64,
    pub name: String,
    pub pictures: Vec<String>,
}
