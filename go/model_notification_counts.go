package arcadia

type NotificationCounts struct {
	AnnounceErrors          int32 `json:"announce_errors"`
	Announcements           int32 `json:"announcements"`
	ArtistTitleGroups       int32 `json:"artist_title_groups"`
	Collages                int32 `json:"collages"`
	Conversations           int32 `json:"conversations"`
	ForumSubCategoryThreads int32 `json:"forum_sub_category_threads"`
	ForumThreadPosts        int32 `json:"forum_thread_posts"`
	HitAndRuns              int32 `json:"hit_and_runs"`
	Mentions                int32 `json:"mentions"`
	ReseedRequests          int32 `json:"reseed_requests"`
	StaffPmMessages         int32 `json:"staff_pm_messages"`
	TitleGroupComments      int32 `json:"title_group_comments"`
	TitleGroupTorrents      int32 `json:"title_group_torrents"`
	TorrentDeletions        int32 `json:"torrent_deletions"`
	TorrentRequestComments  int32 `json:"torrent_request_comments"`
}
