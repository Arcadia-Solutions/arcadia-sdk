use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_css_sheet(
    configuration: &Configuration,
    user_created_css_sheet: models::UserCreatedCssSheet,
) -> Result<models::EditCssSheet200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/css-sheets")
        .json(&user_created_css_sheet);
    super::send_json(builder).await
}

pub async fn edit_css_sheet(
    configuration: &Configuration,
    edited_css_sheet: models::EditedCssSheet,
) -> Result<models::EditCssSheet200Response, Error> {
    let builder =
        super::request(configuration, Method::PUT, "/api/css-sheets").json(&edited_css_sheet);
    super::send_json(builder).await
}

pub async fn get_css_sheet(
    configuration: &Configuration,
    name: &str,
) -> Result<models::EditCssSheet200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        &format!("/api/css-sheets/{name}", name = super::urlencode(name)),
    );
    super::send_json(builder).await
}

pub async fn get_css_sheet_content(
    configuration: &Configuration,
    name: &str,
) -> Result<reqwest::Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        &format!("/api/css/{name}.css", name = super::urlencode(name)),
    );
    super::send(builder).await
}

pub async fn get_css_sheets(
    configuration: &Configuration,
) -> Result<models::GetCssSheets200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/css-sheets");
    super::send_json(builder).await
}
