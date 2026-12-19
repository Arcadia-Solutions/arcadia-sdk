package arcadia

type HomeStats struct {
	Artists                int64 `json:"artists"`
	Collages               int64 `json:"collages"`
	EnabledUsers           int64 `json:"enabled_users"`
	ForumPosts             int64 `json:"forum_posts"`
	ForumThreads           int64 `json:"forum_threads"`
	Leechers               int64 `json:"leechers"`
	Peers                  int64 `json:"peers"`
	Seeders                int64 `json:"seeders"`
	Series                 int64 `json:"series"`
	Snatches               int64 `json:"snatches"`
	TitleGroupComments     int64 `json:"title_group_comments"`
	TitleGroupRatings      int64 `json:"title_group_ratings"`
	Titles                 int64 `json:"titles"`
	TorrentRequestComments int64 `json:"torrent_request_comments"`
	TorrentRequests        int64 `json:"torrent_requests"`
	TorrentRequestsFilled  int64 `json:"torrent_requests_filled"`
	Torrents               int64 `json:"torrents"`
	UsersActiveThisMonth   int64 `json:"users_active_this_month"`
	UsersActiveThisWeek    int64 `json:"users_active_this_week"`
	UsersActiveToday       int64 `json:"users_active_today"`
}
