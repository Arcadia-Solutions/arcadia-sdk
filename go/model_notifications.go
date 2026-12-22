package arcadia

type Notifications struct {
	AnnounceErrors          []NotificationAnnounceError          `json:"announce_errors"`
	ArtistTitleGroups       []NotificationArtistTitleGroup       `json:"artist_title_groups"`
	Collages                []NotificationCollage                `json:"collages"`
	ForumSubCategoryThreads []NotificationForumSubCategoryThread `json:"forum_sub_category_threads"`
	ForumThreadPosts        []NotificationForumThreadPost        `json:"forum_thread_posts"`
	HitAndRuns              []NotificationHitAndRun              `json:"hit_and_runs"`
	Mentions                []NotificationMention                `json:"mentions"`
	ReseedRequests          []NotificationReseedRequest          `json:"reseed_requests"`
	StaffPmMessages         []NotificationStaffPmMessage         `json:"staff_pm_messages"`
	TitleGroupComments      []NotificationTitleGroupComment      `json:"title_group_comments"`
	TitleGroupTorrents      []NotificationTitleGroupTorrent      `json:"title_group_torrents"`
	TorrentDeletions        []NotificationTorrentDeletion        `json:"torrent_deletions"`
	TorrentRequestComments  []NotificationTorrentRequestComment  `json:"torrent_request_comments"`
}
