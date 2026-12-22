use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentSearch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collage_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition_group_book_format: Option<Vec<models::BookFormat>>,
    /// hyphens and spaces are ignored
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition_group_isbn_13: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition_group_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition_group_source: Option<Vec<models::Source>>,
    pub order_by_column: models::TorrentSearchOrderByColumn,
    pub order_by_direction: models::OrderByDirection,
    /// the domain of the website whose ratings are sorted by with `title_group_public_rating` or `title_group_public_rating_votes`, ignored otherwise
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by_public_rating_domain: Option<String>,
    pub page: i64,
    pub page_size: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_category: Option<Vec<models::TitleGroupCategory>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_content_type: Option<Vec<models::ContentType>>,
    pub title_group_include_empty_groups: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_tags: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_created_by_id: Option<i32>,
    /// resolved into `torrent_created_by_id` by the search handler
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_created_by_username: Option<String>,
    /// only the torrents this user has a confirmed hit and run on
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_hit_and_run_by_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_language: Option<Vec<models::Language>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_reported: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_snatched_by_id: Option<i32>,
    /// resolved into `torrent_snatched_by_id` by the search handler
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_snatched_by_username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_staff_checked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_trumpable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrent_video_resolution: Option<Vec<models::VideoResolution>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id_bookmarks: Option<i64>,
}
