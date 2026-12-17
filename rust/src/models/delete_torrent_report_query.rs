use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeleteTorrentReportQuery {
    pub torrent_report_id: i64,
}
