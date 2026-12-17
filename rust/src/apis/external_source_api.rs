use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

/// Gets the data of a resource from an external source, be it one bundled with arcadia or one provided by a plugin declared by the instance administrator.
pub async fn get_external_source_data(
    configuration: &Configuration,
    source_id: &str,
    url: &str,
    content_type: Option<&str>,
) -> Result<models::GetExternalSourceData200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        &format!(
            "/api/external-sources/{source_id}",
            source_id = super::urlencode(source_id)
        ),
    )
    .query(&[("url", url)])
    .query(&[("content_type", content_type)]);
    super::send_json(builder).await
}
