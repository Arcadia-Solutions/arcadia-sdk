package arcadia

// NotificationKind The notification tabs whose notifications can all be marked as read at once
type NotificationKind string

const (
	NotificationKindMentions                NotificationKind = "mentions"
	NotificationKindForumSubCategoryThreads NotificationKind = "forum_sub_category_threads"
	NotificationKindForumThreadPosts        NotificationKind = "forum_thread_posts"
	NotificationKindTitleGroupComments      NotificationKind = "title_group_comments"
	NotificationKindTitleGroupTorrents      NotificationKind = "title_group_torrents"
	NotificationKindReseedRequests          NotificationKind = "reseed_requests"
	NotificationKindArtistTitleGroups       NotificationKind = "artist_title_groups"
	NotificationKindCollages                NotificationKind = "collages"
	NotificationKindTorrentRequestComments  NotificationKind = "torrent_request_comments"
	NotificationKindTorrentDeletions        NotificationKind = "torrent_deletions"
	NotificationKindHitAndRuns              NotificationKind = "hit_and_runs"
)
