use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_staff_pm(
    configuration: &Configuration,
    user_created_staff_pm: models::UserCreatedStaffPm,
) -> Result<models::CreateStaffPm201Response, Error> {
    let builder =
        super::request(configuration, Method::POST, "/api/staff-pms").json(&user_created_staff_pm);
    super::send_json(builder).await
}

pub async fn create_staff_pm_message(
    configuration: &Configuration,
    user_created_staff_pm_message: models::UserCreatedStaffPmMessage,
) -> Result<models::CreateStaffPmMessage201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/staff-pms/messages")
        .json(&user_created_staff_pm_message);
    super::send_json(builder).await
}

pub async fn get_staff_pm(
    configuration: &Configuration,
    id: i64,
) -> Result<models::GetStaffPm200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        &format!("/api/staff-pms/{id}", id = id),
    );
    super::send_json(builder).await
}

pub async fn list_staff_pms(
    configuration: &Configuration,
) -> Result<models::ListStaffPms200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/staff-pms");
    super::send_json(builder).await
}

pub async fn resolve_staff_pm(
    configuration: &Configuration,
    id: i64,
) -> Result<models::CreateStaffPm201Response, Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/staff-pms/{id}/resolve", id = id),
    );
    super::send_json(builder).await
}

pub async fn unresolve_staff_pm(
    configuration: &Configuration,
    id: i64,
) -> Result<models::CreateStaffPm201Response, Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/staff-pms/{id}/unresolve", id = id),
    );
    super::send_json(builder).await
}
