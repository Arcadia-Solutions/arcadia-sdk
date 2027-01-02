use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn award_user_badge(
    configuration: &Configuration,
    user_badge_manual_award: models::UserBadgeManualAward,
) -> Result<models::AwardUserBadge201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/user-badges/award")
        .json(&user_badge_manual_award);
    super::send_json(builder).await
}

pub async fn create_user_badge(
    configuration: &Configuration,
    user_created_user_badge: models::UserCreatedUserBadge,
) -> Result<models::EditUserBadge200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/user-badges")
        .json(&user_created_user_badge);
    super::send_json(builder).await
}

pub async fn delete_user_badge(configuration: &Configuration, id: i32) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/user-badges/{id}", id = id),
    );
    super::send(builder).await.map(drop)
}

pub async fn edit_user_badge(
    configuration: &Configuration,
    edited_user_badge: models::EditedUserBadge,
) -> Result<models::EditUserBadge200Response, Error> {
    let builder =
        super::request(configuration, Method::PUT, "/api/user-badges").json(&edited_user_badge);
    super::send_json(builder).await
}

/// The secret badges are hidden from the viewers lacking the `view_invisible_user_badges` permission
pub async fn list_user_badges(
    configuration: &Configuration,
) -> Result<models::ListUserBadges200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/user-badges");
    super::send_json(builder).await
}

/// The user and every badge they earned, most recently earned first
pub async fn list_user_earned_badges(
    configuration: &Configuration,
    user_id: i32,
) -> Result<models::ListUserEarnedBadges200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/user-badges/earned")
        .query(&[("user_id", user_id)]);
    super::send_json(builder).await
}

pub async fn reorder_user_badges(
    configuration: &Configuration,
    reorder_user_badges: models::ReorderUserBadges,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::PUT, "/api/user-badges/reorder")
        .json(&reorder_user_badges);
    super::send(builder).await.map(drop)
}

pub async fn revoke_user_earned_badge(configuration: &Configuration, id: i32) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/user-badges/award/{id}", id = id),
    );
    super::send(builder).await.map(drop)
}
