use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_artist_affiliation(
    configuration: &Configuration,
    user_created_affiliated_artist: Vec<models::UserCreatedAffiliatedArtist>,
) -> Result<models::CreateArtistAffiliation200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/affiliated-artists")
        .json(&user_created_affiliated_artist);
    super::send_json(builder).await
}

pub async fn delete_artist_affiliation(
    configuration: &Configuration,
    remove_affiliated_artists_form: models::RemoveAffiliatedArtistsForm,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/affiliated-artists")
        .json(&remove_affiliated_artists_form);
    super::send(builder).await.map(drop)
}
