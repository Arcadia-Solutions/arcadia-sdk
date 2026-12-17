use crate::models;
use serde::{Deserialize, Serialize};

/// An artist as returned by a scraper, before it has been created in the database.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ScrapedAffiliatedArtist {
    pub aliases: Vec<String>,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_links: Option<Vec<String>>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    pub pictures: Vec<String>,
    pub roles: Vec<models::ArtistRole>,
}
