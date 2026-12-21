package arcadia

type PublicProfile struct {
	EarnedBadges []UserEarnedBadgeWithDetails `json:"earned_badges"`
	// only sent to the users who can see foreign invitations
	InviteInfo               *InviteInfo               `json:"invite_info,omitempty"`
	LastFiveSnatchedTorrents []TitleGroupHierarchyLite `json:"last_five_snatched_torrents"`
	LastFiveUploadedTorrents []TitleGroupHierarchyLite `json:"last_five_uploaded_torrents"`
	TorrentClients           []TorrentClient           `json:"torrent_clients"`
	User                     PublicUser                `json:"user"`
}
