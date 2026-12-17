use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestBounty {
    pub bonus_points: i64,
    pub upload: i64,
}
