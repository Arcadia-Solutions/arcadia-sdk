use serde::{Deserialize, Serialize};

/// Announce errors that are reported to the user, the other ones are either client bugs or can't be attributed to a user
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum AnnounceErrorCode {
    #[default]
    #[serde(rename = "torrent_client_not_in_whitelist")]
    TorrentClientNotInWhitelist,
    #[serde(rename = "info_hash_not_found")]
    InfoHashNotFound,
    #[serde(rename = "torrent_is_deleted")]
    TorrentIsDeleted,
    #[serde(rename = "peers_per_torrent_per_user_limit")]
    PeersPerTorrentPerUserLimit,
    #[serde(rename = "snatch_limit_reached")]
    SnatchLimitReached,
    #[serde(rename = "insufficient_bonus_points")]
    InsufficientBonusPoints,
}

impl std::fmt::Display for AnnounceErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TorrentClientNotInWhitelist => "torrent_client_not_in_whitelist",
            Self::InfoHashNotFound => "info_hash_not_found",
            Self::TorrentIsDeleted => "torrent_is_deleted",
            Self::PeersPerTorrentPerUserLimit => "peers_per_torrent_per_user_limit",
            Self::SnatchLimitReached => "snatch_limit_reached",
            Self::InsufficientBonusPoints => "insufficient_bonus_points",
        })
    }
}
