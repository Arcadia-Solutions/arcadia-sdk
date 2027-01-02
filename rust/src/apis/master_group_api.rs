use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn edit_master_group(
    configuration: &Configuration,
    edited_master_group: models::EditedMasterGroup,
) -> Result<models::EditMasterGroup200Response, Error> {
    let builder =
        super::request(configuration, Method::PUT, "/api/master-groups").json(&edited_master_group);
    super::send_json(builder).await
}

pub async fn link_title_groups_in_master_group(
    configuration: &Configuration,
    link_title_groups_in_master_group_request: models::LinkTitleGroupsInMasterGroupRequest,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/master-groups/title-group",
    )
    .json(&link_title_groups_in_master_group_request);
    super::send(builder).await.map(drop)
}

pub async fn remove_title_group_from_master_group(
    configuration: &Configuration,
    remove_title_group_from_master_group_request: models::RemoveTitleGroupFromMasterGroupRequest,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        "/api/master-groups/title-group",
    )
    .json(&remove_title_group_from_master_group_request);
    super::send(builder).await.map(drop)
}
