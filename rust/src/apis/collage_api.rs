use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_collage(
    configuration: &Configuration,
    user_created_collage: models::UserCreatedCollage,
) -> Result<models::EditCollage200Response, Error> {
    let builder =
        super::request(configuration, Method::POST, "/api/collages").json(&user_created_collage);
    super::send_json(builder).await
}

pub async fn delete_collage(configuration: &Configuration, collage_id: i64) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/collages")
        .query(&[("collage_id", collage_id)]);
    super::send(builder).await.map(drop)
}

pub async fn delete_collage_entry(
    configuration: &Configuration,
    collage_id: i64,
    title_group_id: i32,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/collages/entries")
        .query(&[("collage_id", collage_id)])
        .query(&[("title_group_id", title_group_id)]);
    super::send(builder).await.map(drop)
}

pub async fn edit_collage(
    configuration: &Configuration,
    edited_collage: models::EditedCollage,
) -> Result<models::EditCollage200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/collages").json(&edited_collage);
    super::send_json(builder).await
}

pub async fn get_collage(
    configuration: &Configuration,
    id: i64,
) -> Result<models::GetCollage200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/collages").query(&[("id", id)]);
    super::send_json(builder).await
}

/// Returns the collages the entries were added to
pub async fn inserts_entries_into_a_collage(
    configuration: &Configuration,
    user_created_collage_entry: Vec<models::UserCreatedCollageEntry>,
) -> Result<models::InsertsEntriesIntoACollage201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/collages/entries")
        .json(&user_created_collage_entry);
    super::send_json(builder).await
}
