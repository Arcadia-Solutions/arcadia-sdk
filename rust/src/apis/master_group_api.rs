use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_master_group(
    configuration: &Configuration,
    user_created_master_group: models::UserCreatedMasterGroup,
) -> Result<models::CreateMasterGroup200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/master-groups")
        .json(&user_created_master_group);
    super::send_json(builder).await
}
