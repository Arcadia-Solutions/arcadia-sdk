use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_artists(
    configuration: &Configuration,
    user_created_artist: Vec<models::UserCreatedArtist>,
) -> Result<models::CreateArtists201Response, Error> {
    let builder =
        super::request(configuration, Method::POST, "/api/artists").json(&user_created_artist);
    super::send_json(builder).await
}

pub async fn delete_artist(configuration: &Configuration, artist_id: i64) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/artists")
        .query(&[("artist_id", artist_id)]);
    super::send(builder).await.map(drop)
}

pub async fn edit_artist(
    configuration: &Configuration,
    edited_artist: models::EditedArtist,
) -> Result<models::EditArtist200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/artists").json(&edited_artist);
    super::send_json(builder).await
}

pub async fn get_artist(
    configuration: &Configuration,
    id: i64,
) -> Result<models::GetArtist200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/artists").query(&[("id", id)]);
    super::send_json(builder).await
}
