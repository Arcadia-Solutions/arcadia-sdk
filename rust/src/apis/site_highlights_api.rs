use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_site_highlight(
    configuration: &Configuration,
    create_site_highlight: models::CreateSiteHighlight,
) -> Result<models::CreateSiteHighlight200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/site-highlights")
        .json(&create_site_highlight);
    super::send_json(builder).await
}

pub async fn delete_site_highlight(configuration: &Configuration, id: i32) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/site-highlights/{id}", id = id),
    );
    super::send(builder).await.map(drop)
}

pub async fn edit_site_highlight(
    configuration: &Configuration,
    id: i32,
    edit_site_highlight: models::EditSiteHighlight,
) -> Result<models::CreateSiteHighlight200Response, Error> {
    let builder = super::request(
        configuration,
        Method::PUT,
        &format!("/api/site-highlights/{id}", id = id),
    )
    .json(&edit_site_highlight);
    super::send_json(builder).await
}

pub async fn list_site_highlights(
    configuration: &Configuration,
) -> Result<models::ListSiteHighlights200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/site-highlights");
    super::send_json(builder).await
}
