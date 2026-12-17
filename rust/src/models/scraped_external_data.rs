use crate::models;
use serde::{Deserialize, Serialize};

/// The data returned by an external source plugin. Artists are given by name, arcadia creates them and turns them into affiliated artists.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ScrapedExternalData {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub affiliated_artists: Option<Vec<models::ScrapedAffiliatedArtist>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition_group: Option<models::UserCreatedEditionGroup>,
    /// The isbn-10 of a book, converted into the edition group's isbn-13 when the plugin gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isbn_10: Option<String>,
    /// The rating found on the scraped page, saved before the title group is created so it does not have to be asked for again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_rating: Option<models::ScrapedPublicRating>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group: Option<models::UserCreatedTitleGroup>,
}
