use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentFileList {
    pub files: Vec<models::TorrentFileEntry>,
    pub parent_folder: String,
}
