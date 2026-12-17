use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_edition_group(
    configuration: &Configuration,
    user_created_edition_group: models::UserCreatedEditionGroup,
) -> Result<models::EditEditionGroup200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/edition-groups")
        .json(&user_created_edition_group);
    super::send_json(builder).await
}

pub async fn delete_edition_group(
    configuration: &Configuration,
    edition_group_id: i32,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/edition-groups")
        .query(&[("edition_group_id", edition_group_id)]);
    super::send(builder).await.map(drop)
}

pub async fn edit_edition_group(
    configuration: &Configuration,
    edited_edition_group: models::EditedEditionGroup,
) -> Result<models::EditEditionGroup200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/edition-groups")
        .json(&edited_edition_group);
    super::send_json(builder).await
}
