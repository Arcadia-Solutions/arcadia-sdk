use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedTorrentRequestComment {
    pub content: String,
    pub torrent_request_id: i64,
}
