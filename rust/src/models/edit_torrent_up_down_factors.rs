use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditTorrentUpDownFactors {
    pub download_factor: i32,
    pub torrent_id: i32,
    pub upload_factor: i32,
}
