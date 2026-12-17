use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestFill {
    pub torrent_id: i32,
    pub torrent_request_id: i64,
}
