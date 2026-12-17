use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedTorrentReport {
    pub description: String,
    pub reported_torrent_id: i32,
}
