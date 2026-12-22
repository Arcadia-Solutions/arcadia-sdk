use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Notifications {
    pub announce_errors: Vec<models::NotificationAnnounceError>,
    pub artist_title_groups: Vec<models::NotificationArtistTitleGroup>,
    pub collages: Vec<models::NotificationCollage>,
    pub forum_sub_category_threads: Vec<models::NotificationForumSubCategoryThread>,
    pub forum_thread_posts: Vec<models::NotificationForumThreadPost>,
    pub hit_and_runs: Vec<models::NotificationHitAndRun>,
    pub mentions: Vec<models::NotificationMention>,
    pub reseed_requests: Vec<models::NotificationReseedRequest>,
    pub staff_pm_messages: Vec<models::NotificationStaffPmMessage>,
    pub title_group_comments: Vec<models::NotificationTitleGroupComment>,
    pub title_group_torrents: Vec<models::NotificationTitleGroupTorrent>,
    pub torrent_deletions: Vec<models::NotificationTorrentDeletion>,
    pub torrent_request_comments: Vec<models::NotificationTorrentRequestComment>,
}
