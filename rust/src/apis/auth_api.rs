use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn confirm_email(
    configuration: &Configuration,
    user_confirmed_email: models::UserConfirmedEmail,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/auth/confirm-email")
        .json(&user_confirmed_email);
    super::send(builder).await.map(drop)
}

pub async fn i_rc_auth_callback(
    configuration: &Configuration,
    irc_auth_request: models::IrcAuthRequest,
) -> Result<models::IrcAuthCallback200Response, Error> {
    let builder =
        super::request(configuration, Method::POST, "/api/auth/irc").json(&irc_auth_request);
    super::send_json(builder).await
}

pub async fn login(
    configuration: &Configuration,
    login: models::Login,
) -> Result<models::Login200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/auth/login").json(&login);
    super::send_json(builder).await
}

pub async fn logout(configuration: &Configuration) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/auth/logout");
    super::send(builder).await.map(drop)
}

pub async fn refresh_token(
    configuration: &Configuration,
    refresh_token: models::RefreshToken,
) -> Result<models::Login200Response, Error> {
    let builder =
        super::request(configuration, Method::POST, "/api/auth/refresh-token").json(&refresh_token);
    super::send_json(builder).await
}

pub async fn register(
    configuration: &Configuration,
    register: models::Register,
) -> Result<models::Register201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/auth/register").json(&register);
    super::send_json(builder).await
}

pub async fn request_password_reset(
    configuration: &Configuration,
    user_requested_password_reset: models::UserRequestedPasswordReset,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/auth/request-password-reset",
    )
    .json(&user_requested_password_reset);
    super::send(builder).await.map(drop)
}

pub async fn reset_password(
    configuration: &Configuration,
    user_reset_password: models::UserResetPassword,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/auth/reset-password")
        .json(&user_reset_password);
    super::send(builder).await.map(drop)
}
