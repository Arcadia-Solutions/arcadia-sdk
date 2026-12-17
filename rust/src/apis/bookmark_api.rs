use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_title_group_bookmark(
    configuration: &Configuration,
    user_created_title_group_bookmark: models::UserCreatedTitleGroupBookmark,
) -> Result<models::GetTitleGroupBookmark200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/title-group-bookmarks")
        .json(&user_created_title_group_bookmark);
    super::send_json(builder).await
}

pub async fn edit_title_group_bookmark(
    configuration: &Configuration,
    edited_title_group_bookmark: models::EditedTitleGroupBookmark,
) -> Result<models::GetTitleGroupBookmark200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/title-group-bookmarks")
        .json(&edited_title_group_bookmark);
    super::send_json(builder).await
}

pub async fn get_title_group_bookmark(
    configuration: &Configuration,
    id: i64,
) -> Result<models::GetTitleGroupBookmark200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/title-group-bookmarks")
        .query(&[("id", id)]);
    super::send_json(builder).await
}

pub async fn remove_title_group_bookmark(
    configuration: &Configuration,
    id: i64,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/title-group-bookmarks")
        .query(&[("id", id)]);
    super::send(builder).await.map(drop)
}
