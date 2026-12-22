use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationCounts {
    pub announce_errors: i32,
    pub announcements: i32,
    pub artist_title_groups: i32,
    pub collages: i32,
    pub conversations: i32,
    pub forum_sub_category_threads: i32,
    pub forum_thread_posts: i32,
    pub hit_and_runs: i32,
    pub mentions: i32,
    pub reseed_requests: i32,
    pub staff_pm_messages: i32,
    pub title_group_comments: i32,
    pub title_group_torrents: i32,
    pub torrent_deletions: i32,
    pub torrent_request_comments: i32,
}
