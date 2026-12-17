use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn apply_tag_to_title_group(
    configuration: &Configuration,
    applied_title_group_tag: models::AppliedTitleGroupTag,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/title-group-tags/apply")
        .json(&applied_title_group_tag);
    super::send(builder).await.map(drop)
}

pub async fn create_title_group_tag(
    configuration: &Configuration,
    user_created_title_group_tag: models::UserCreatedTitleGroupTag,
) -> Result<models::EditTitleGroupTag200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/title-group-tags")
        .json(&user_created_title_group_tag);
    super::send_json(builder).await
}

pub async fn delete_title_group_tag(
    configuration: &Configuration,
    delete_title_group_tag_request: models::DeleteTitleGroupTagRequest,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/title-group-tags")
        .json(&delete_title_group_tag_request);
    super::send(builder).await.map(drop)
}

pub async fn edit_title_group_tag(
    configuration: &Configuration,
    edited_title_group_tag: models::EditedTitleGroupTag,
) -> Result<models::EditTitleGroupTag200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/title-group-tags")
        .json(&edited_title_group_tag);
    super::send_json(builder).await
}

pub async fn merge_title_group_tags(
    configuration: &Configuration,
    merge_title_group_tags_request: models::MergeTitleGroupTagsRequest,
) -> Result<models::EditTitleGroupTag200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/title-group-tags/merge")
        .json(&merge_title_group_tags_request);
    super::send_json(builder).await
}

pub async fn remove_tag_from_title_group(
    configuration: &Configuration,
    removed_title_group_tag: models::RemovedTitleGroupTag,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        "/api/title-group-tags/remove",
    )
    .json(&removed_title_group_tag);
    super::send(builder).await.map(drop)
}

pub async fn restore_title_group_tag(
    configuration: &Configuration,
    restore_title_group_tag_request: models::RestoreTitleGroupTagRequest,
) -> Result<models::EditTitleGroupTag200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/title-group-tags/restore")
        .json(&restore_title_group_tag_request);
    super::send_json(builder).await
}

pub async fn search_title_group_applied_tags(
    configuration: &Configuration,
    exclude_title_group_creator: bool,
    page: i32,
    page_size: i32,
    order_by_column: models::TitleGroupAppliedTagOrderByColumn,
    order_by_direction: models::OrderByDirection,
    tag_name: Option<&str>,
    username: Option<&str>,
    title_group_name: Option<&str>,
    content_type: Option<models::ContentType>,
    user_applied_tags_after: Option<chrono::DateTime<chrono::FixedOffset>>,
    user_applied_tags_before: Option<chrono::DateTime<chrono::FixedOffset>>,
) -> Result<models::SearchTitleGroupAppliedTags200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/title-group-tags/applied")
        .query(&[("tag_name", tag_name)])
        .query(&[("username", username)])
        .query(&[("title_group_name", title_group_name)])
        .query(&[("content_type", content_type)])
        .query(&[("user_applied_tags_after", user_applied_tags_after)])
        .query(&[("user_applied_tags_before", user_applied_tags_before)])
        .query(&[("exclude_title_group_creator", exclude_title_group_creator)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)]);
    super::send_json(builder).await
}
