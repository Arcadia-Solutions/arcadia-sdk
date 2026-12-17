use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestFillResponse {
    pub filler_is_uploader: bool,
}
