use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SetTorrentStaffChecked {
    pub staff_checked: bool,
    pub torrent_id: i32,
}
