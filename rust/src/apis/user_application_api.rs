use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_user_application(
    configuration: &Configuration,
    user_created_user_application: models::UserCreatedUserApplication,
) -> Result<models::CreateUserApplication201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/auth/apply")
        .json(&user_created_user_application);
    super::send_json(builder).await
}

pub async fn get_user_applications(
    configuration: &Configuration,
    page_size: Option<i64>,
    page: Option<i64>,
    status: Option<&str>,
) -> Result<models::GetUserApplications200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/user-applications")
        .query(&[("page_size", page_size)])
        .query(&[("page", page)])
        .query(&[("status", status)]);
    super::send_json(builder).await
}

pub async fn update_user_application_status(
    configuration: &Configuration,
    update_user_application: models::UpdateUserApplication,
) -> Result<models::CreateUserApplication201Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/user-applications")
        .json(&update_user_application);
    super::send_json(builder).await
}
