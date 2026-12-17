use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn delete_all_user_edit_change_logs(configuration: &Configuration) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        "/api/user-edit-change-logs/all",
    );
    super::send(builder).await.map(drop)
}

pub async fn delete_user_edit_change_log(
    configuration: &Configuration,
    id: i64,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/user-edit-change-logs")
        .query(&[("id", id)]);
    super::send(builder).await.map(drop)
}

pub async fn search_user_edit_change_logs(
    configuration: &Configuration,
    sort_by_column: models::UserEditChangeLogSortByColumn,
    sort_by_direction: models::OrderByDirection,
    page: i64,
    page_size: i64,
    user_id: Option<i32>,
    item_type: Option<&str>,
) -> Result<models::SearchUserEditChangeLogs200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/user-edit-change-logs")
        .query(&[("user_id", user_id)])
        .query(&[("item_type", item_type)])
        .query(&[("sort_by_column", sort_by_column)])
        .query(&[("sort_by_direction", sort_by_direction)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}
