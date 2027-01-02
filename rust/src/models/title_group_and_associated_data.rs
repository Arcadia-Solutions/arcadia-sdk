use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleGroupAndAssociatedData {
    pub affiliated_artists: Vec<models::AffiliatedArtistHierarchy>,
    pub affiliated_entities: Vec<models::AffiliatedEntityHierarchy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bookmark_id: Option<i64>,
    pub collages: Vec<models::TitleGroupCollage>,
    pub edition_groups: Vec<models::EditionGroupHierarchy>,
    pub in_same_master_group: Vec<models::MasterGroupEntry>,
    pub is_subscribed_to_comments: bool,
    pub is_subscribed_to_torrents: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub master_group: Option<models::MasterGroup>,
    /// the requesting user's rating of this title group
    #[serde(skip_serializing_if = "Option::is_none")]
    pub own_rating: Option<models::TitleGroupRating>,
    pub related_threads: Vec<models::RelatedForumThread>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<models::SeriesLite>,
    pub similar_title_groups: Vec<models::SimilarTitleGroupLite>,
    pub title_group: models::TitleGroup,
    pub title_group_comments: Vec<models::TitleGroupCommentHierarchy>,
    pub torrent_requests: Vec<models::TorrentRequestHierarchyLite>,
}
