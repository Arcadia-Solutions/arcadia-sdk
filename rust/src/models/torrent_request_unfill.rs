use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestUnfill {
    pub reason: String,
    pub torrent_request_id: i64,
}
