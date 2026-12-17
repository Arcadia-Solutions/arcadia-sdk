use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsTorrentRequestWithTitleGroupLiteResultsInner {
    pub affiliated_artists: Vec<models::AffiliatedArtistLite>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<models::SeriesLite>,
    /// when the user subscribed to the request's comments, only set when listing their subscriptions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub title_group: models::TitleGroupLite,
    pub torrent_request: models::TorrentRequestHierarchyLite,
}
