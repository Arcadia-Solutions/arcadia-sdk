use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_torrent_request(
    configuration: &Configuration,
    user_created_torrent_request: models::UserCreatedTorrentRequest,
) -> Result<models::CreateTorrentRequest200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/torrent-requests")
        .json(&user_created_torrent_request);
    super::send_json(builder).await
}

pub async fn create_torrent_request_comment(
    configuration: &Configuration,
    user_created_torrent_request_comment: models::UserCreatedTorrentRequestComment,
) -> Result<models::CreateTorrentRequestComment201Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/torrent-requests/comment")
        .json(&user_created_torrent_request_comment);
    super::send_json(builder).await
}

pub async fn create_torrent_request_vote(
    configuration: &Configuration,
    user_created_torrent_request_vote: models::UserCreatedTorrentRequestVote,
) -> Result<models::CreateTorrentRequestVote200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/torrent-requests/vote")
        .json(&user_created_torrent_request_vote);
    super::send_json(builder).await
}

pub async fn delete_torrent_request(
    configuration: &Configuration,
    torrent_request_to_delete: models::TorrentRequestToDelete,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/torrent-requests")
        .json(&torrent_request_to_delete);
    super::send(builder).await.map(drop)
}

pub async fn delete_torrent_request_comment(
    configuration: &Configuration,
    id: i64,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::DELETE,
        &format!("/api/torrent-requests/comment/{id}", id = id),
    );
    super::send(builder).await.map(drop)
}

pub async fn fill_torrent_request(
    configuration: &Configuration,
    torrent_request_fill: models::TorrentRequestFill,
) -> Result<models::FillTorrentRequest200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/torrent-requests/fill")
        .json(&torrent_request_fill);
    super::send_json(builder).await
}

pub async fn get_torrent_request(
    configuration: &Configuration,
    id: i64,
) -> Result<models::GetTorrentRequest200Response, Error> {
    let builder =
        super::request(configuration, Method::GET, "/api/torrent-requests").query(&[("id", id)]);
    super::send_json(builder).await
}

pub async fn unfill_torrent_request(
    configuration: &Configuration,
    torrent_request_unfill: models::TorrentRequestUnfill,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/torrent-requests/unfill")
        .json(&torrent_request_unfill);
    super::send(builder).await.map(drop)
}
