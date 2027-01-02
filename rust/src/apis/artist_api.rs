use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

/// Returns the artists in the same order as the ones sent. An artist that already exists is returned as it is, which can be seen with its `created_at` attribute.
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

/// The artists whose title groups were snatched the most in the period, cached when they are not filtered by tags
pub async fn get_top_artists(
    configuration: &Configuration,
    period: models::TopPeriod,
    tag_match_mode: models::TagMatchMode,
    tags: Option<Vec<String>>,
) -> Result<models::GetTopArtists200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/artists/top")
        .query(&[("period", period)])
        .query(
            &tags
                .iter()
                .flatten()
                .map(|value| ("tags[]", value))
                .collect::<Vec<_>>(),
        )
        .query(&[("tag_match_mode", tag_match_mode)]);
    super::send_json(builder).await
}

/// The artists whose title groups were snatched the most between the two dates
pub async fn get_top_artists_of_custom_period(
    configuration: &Configuration,
    from: chrono::NaiveDate,
    to: chrono::NaiveDate,
    tag_match_mode: models::TagMatchMode,
    tags: Option<Vec<String>>,
) -> Result<models::GetTopArtists200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/artists/top/custom-period")
        .query(&[("from", from)])
        .query(&[("to", to)])
        .query(
            &tags
                .iter()
                .flatten()
                .map(|value| ("tags[]", value))
                .collect::<Vec<_>>(),
        )
        .query(&[("tag_match_mode", tag_match_mode)]);
    super::send_json(builder).await
}
