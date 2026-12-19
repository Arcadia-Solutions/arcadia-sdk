package arcadia

type Profile struct {
	EarnedBadges             []UserEarnedBadgeWithDetails `json:"earned_badges"`
	LastFiveSnatchedTorrents []TitleGroupHierarchyLite    `json:"last_five_snatched_torrents"`
	LastFiveUploadedTorrents []TitleGroupHierarchyLite    `json:"last_five_uploaded_torrents"`
	TorrentClients           []TorrentClient              `json:"torrent_clients"`
	User                     User                         `json:"user"`
	UserWarnings             []UserWarning                `json:"user_warnings"`
}
