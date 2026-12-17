use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_user_badge_category(
    configuration: &Configuration,
    user_created_user_badge_category: models::UserCreatedUserBadgeCategory,
) -> Result<models::EditUserBadgeCategory200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/user-badge-categories")
        .json(&user_created_user_badge_category);
    super::send_json(builder).await
}

pub async fn delete_user_badge_category(
    configuration: &Configuration,
    id: i32,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/user-badge-categories/{id}", id = id),
    );
    super::send(builder).await.map(drop)
}

pub async fn edit_user_badge_category(
    configuration: &Configuration,
    edited_user_badge_category: models::EditedUserBadgeCategory,
) -> Result<models::EditUserBadgeCategory200Response, Error> {
    let builder = super::request(configuration, Method::PUT, "/api/user-badge-categories")
        .json(&edited_user_badge_category);
    super::send_json(builder).await
}

pub async fn list_user_badge_categories(
    configuration: &Configuration,
) -> Result<models::ListUserBadgeCategories200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/user-badge-categories");
    super::send_json(builder).await
}
