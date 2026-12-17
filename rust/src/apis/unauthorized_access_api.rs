use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn search_unauthorized_access_logs(
    configuration: &Configuration,
    from_date: &str,
    to_date: &str,
    sort_by_column: models::UnauthorizedAccessSortByColumn,
    sort_by_direction: models::OrderByDirection,
    page: i64,
    page_size: i64,
    user_id: Option<i32>,
    permission: Option<models::UserPermission>,
) -> Result<models::SearchUnauthorizedAccessLogs200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/unauthorized-access")
        .query(&[("user_id", user_id)])
        .query(&[("from_date", from_date)])
        .query(&[("to_date", to_date)])
        .query(&[("permission", permission)])
        .query(&[("sort_by_column", sort_by_column)])
        .query(&[("sort_by_direction", sort_by_direction)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)]);
    super::send_json(builder).await
}
