use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdateUploadedTorrentsAnonymity {
    /// `true` marks every torrent uploaded by the user as anonymous, `false` marks them all as not anonymous.
    pub anonymous: bool,
}
