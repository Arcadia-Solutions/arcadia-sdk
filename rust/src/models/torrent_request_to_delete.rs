use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestToDelete {
    pub id: i64,
    /// Optional message sent to the voters, only taken into account when the deletion is done with the delete_torrent_request permission
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Only taken into account when the deletion is done with the delete_torrent_request permission
    pub refund_bounty: bool,
}
