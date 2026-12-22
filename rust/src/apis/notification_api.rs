use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn get_notification_counts(
    configuration: &Configuration,
) -> Result<models::GetNotificationCounts200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/notifications/counts");
    super::send_json(builder).await
}

pub async fn get_notifications(
    configuration: &Configuration,
    include_read: bool,
) -> Result<models::GetNotifications200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/notifications")
        .query(&[("include_read", include_read)]);
    super::send_json(builder).await
}

pub async fn mark_all_notifications_as_read(
    configuration: &Configuration,
    kind: models::NotificationKind,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        &format!("/api/notifications/{kind}/read-all", kind = kind),
    );
    super::send(builder).await.map(drop)
}

pub async fn mark_hit_and_run_notification_as_read(
    configuration: &Configuration,
    torrent_id: i32,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        &format!(
            "/api/notifications/hit-and-runs/{torrent_id}/read",
            torrent_id = torrent_id
        ),
    );
    super::send(builder).await.map(drop)
}

pub async fn mark_reseed_request_notifications_as_read(
    configuration: &Configuration,
    torrent_id: i32,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        &format!(
            "/api/notifications/reseed-requests/{torrent_id}/read",
            torrent_id = torrent_id
        ),
    );
    super::send(builder).await.map(drop)
}

pub async fn mark_torrent_deletion_notifications_as_read(
    configuration: &Configuration,
    mark_torrent_deletions_as_read_form: models::MarkTorrentDeletionsAsReadForm,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/notifications/torrent-deletions/read",
    )
    .json(&mark_torrent_deletions_as_read_form);
    super::send(builder).await.map(drop)
}
