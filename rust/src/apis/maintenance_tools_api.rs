use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

/// Checks and stores the registration ips that were never checked
pub async fn check_missing_registration_ips(
    configuration: &Configuration,
) -> Result<models::CheckMissingRegistrationIps200Response, Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/maintenance-tools/check-missing-registration-ips",
    );
    super::send_json(builder).await
}

/// Deletes the title groups without any undeleted torrent nor torrent request
pub async fn delete_empty_title_groups(
    configuration: &Configuration,
    delete_empty_title_groups_request: models::DeleteEmptyTitleGroupsRequest,
) -> Result<models::DeleteEmptyTitleGroups200Response, Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/maintenance-tools/delete-empty-title-groups",
    )
    .json(&delete_empty_title_groups_request);
    super::send_json(builder).await
}

/// Creates the missing ratings of every title group's external links, they are fetched in the background
pub async fn fetch_missing_public_ratings(
    configuration: &Configuration,
) -> Result<models::FetchMissingPublicRatings200Response, Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/maintenance-tools/fetch-missing-public-ratings",
    );
    super::send_json(builder).await
}

/// The title groups without any undeleted torrent nor torrent request
pub async fn get_empty_title_groups(
    configuration: &Configuration,
    created_after: Option<chrono::DateTime<chrono::FixedOffset>>,
    created_before: Option<chrono::DateTime<chrono::FixedOffset>>,
    count_only: Option<bool>,
) -> Result<models::GetEmptyTitleGroups200Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        "/api/maintenance-tools/empty-title-groups",
    )
    .query(&[("created_after", created_after)])
    .query(&[("created_before", created_before)])
    .query(&[("count_only", count_only)]);
    super::send_json(builder).await
}

pub async fn recompute_cached_amounts(configuration: &Configuration) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/maintenance-tools/recompute-cached-amounts",
    );
    super::send(builder).await.map(drop)
}

pub async fn rehash_torrents_with_source_tag(
    configuration: &Configuration,
) -> Result<models::RehashTorrentsWithSourceTag200Response, Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/maintenance-tools/rehash-torrents",
    );
    super::send_json(builder).await
}
