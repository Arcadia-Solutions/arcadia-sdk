use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestAndAssociatedData {
    pub affiliated_artists: Vec<models::AffiliatedArtistHierarchy>,
    pub comments: Vec<models::TorrentRequestCommentHierarchy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filled_by_user: Option<models::UserLite>,
    pub is_subscribed_to_comments: bool,
    pub series: models::SeriesLite,
    pub title_group: models::TitleGroup,
    pub torrent_request: models::TorrentRequest,
    /// Only returned to users with the manage_unfilled_requests permission
    pub unfills: Vec<models::TorrentRequestUnfillHierarchy>,
    pub votes: Vec<models::TorrentRequestVoteHierarchy>,
}
