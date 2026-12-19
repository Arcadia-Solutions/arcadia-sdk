package arcadia

type TorrentRequestAndAssociatedData struct {
	AffiliatedArtists      []AffiliatedArtistHierarchy      `json:"affiliated_artists"`
	Comments               []TorrentRequestCommentHierarchy `json:"comments"`
	FilledByUser           *UserLite                        `json:"filled_by_user,omitempty"`
	IsSubscribedToComments bool                             `json:"is_subscribed_to_comments"`
	Series                 SeriesLite                       `json:"series"`
	TitleGroup             TitleGroup                       `json:"title_group"`
	TorrentRequest         TorrentRequest                   `json:"torrent_request"`
	// Only returned to users with the manage_unfilled_requests permission
	Unfills []TorrentRequestUnfillHierarchy `json:"unfills"`
	Votes   []TorrentRequestVoteHierarchy   `json:"votes"`
}
