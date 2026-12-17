use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn add_title_group_to_series(
    configuration: &Configuration,
    add_title_group_to_series_request: models::AddTitleGroupToSeriesRequest,
) -> Result<models::AddTitleGroupToSeries200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/series/title-group")
        .json(&add_title_group_to_series_request);
    super::send_json(builder).await
}

pub async fn create_series(
    configuration: &Configuration,
    user_created_series: models::UserCreatedSeries,
) -> Result<models::EditSeries200Response, Error> {
    let builder =
        super::request(configuration, Method::POST, "/api/series").json(&user_created_series);
    super::send_json(builder).await
}

pub async fn delete_series(configuration: &Configuration, id: i64) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/series").query(&[("id", id)]);
    super::send(builder).await.map(drop)
}

pub async fn edit_series(
    configuration: &Configuration,
    edited_series: models::EditedSeries,
) -> Result<models::EditSeries200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/series").json(&edited_series);
    super::send_json(builder).await
}

pub async fn get_series(
    configuration: &Configuration,
    id: i64,
) -> Result<models::GetSeries200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/series").query(&[("id", id)]);
    super::send_json(builder).await
}

pub async fn remove_title_group_from_series(
    configuration: &Configuration,
    remove_title_group_from_series_request: models::RemoveTitleGroupFromSeriesRequest,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/series/title-group")
        .json(&remove_title_group_from_series_request);
    super::send(builder).await.map(drop)
}
