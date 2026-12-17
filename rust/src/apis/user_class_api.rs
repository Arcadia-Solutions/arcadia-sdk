use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_user_class(
    configuration: &Configuration,
    user_created_user_class: models::UserCreatedUserClass,
) -> Result<models::CreateUserClass201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/user-classes")
        .json(&user_created_user_class);
    super::send_json(builder).await
}

pub async fn delete_user_class(
    configuration: &Configuration,
    name: &str,
    delete_user_class: models::DeleteUserClass,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/user-classes/{name}", name = super::urlencode(name)),
    )
    .json(&delete_user_class);
    super::send(builder).await.map(drop)
}

pub async fn edit_user_class(
    configuration: &Configuration,
    name: &str,
    edited_user_class: models::EditedUserClass,
) -> Result<models::CreateUserClass201Response, Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/user-classes/{name}", name = super::urlencode(name)),
    )
    .json(&edited_user_class);
    super::send_json(builder).await
}

pub async fn get_all_user_classes(
    configuration: &Configuration,
) -> Result<models::GetAllUserClasses200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/user-classes");
    super::send_json(builder).await
}
