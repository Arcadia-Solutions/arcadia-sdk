use serde::{Deserialize, Serialize};

/// The notification tabs whose notifications can all be marked as read at once
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum NotificationKind {
    #[default]
    #[serde(rename = "mentions")]
    Mentions,
    #[serde(rename = "forum_sub_category_threads")]
    ForumSubCategoryThreads,
    #[serde(rename = "forum_thread_posts")]
    ForumThreadPosts,
    #[serde(rename = "title_group_comments")]
    TitleGroupComments,
    #[serde(rename = "title_group_torrents")]
    TitleGroupTorrents,
    #[serde(rename = "reseed_requests")]
    ReseedRequests,
    #[serde(rename = "artist_title_groups")]
    ArtistTitleGroups,
    #[serde(rename = "collages")]
    Collages,
    #[serde(rename = "torrent_request_comments")]
    TorrentRequestComments,
    #[serde(rename = "torrent_deletions")]
    TorrentDeletions,
    #[serde(rename = "hit_and_runs")]
    HitAndRuns,
}

impl std::fmt::Display for NotificationKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Mentions => "mentions",
            Self::ForumSubCategoryThreads => "forum_sub_category_threads",
            Self::ForumThreadPosts => "forum_thread_posts",
            Self::TitleGroupComments => "title_group_comments",
            Self::TitleGroupTorrents => "title_group_torrents",
            Self::ReseedRequests => "reseed_requests",
            Self::ArtistTitleGroups => "artist_title_groups",
            Self::Collages => "collages",
            Self::TorrentRequestComments => "torrent_request_comments",
            Self::TorrentDeletions => "torrent_deletions",
            Self::HitAndRuns => "hit_and_runs",
        })
    }
}
