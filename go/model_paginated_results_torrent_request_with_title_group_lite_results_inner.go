package arcadia

import "time"

type PaginatedResultsTorrentRequestWithTitleGroupLiteResultsInner struct {
	AffiliatedArtists []AffiliatedArtistLite `json:"affiliated_artists"`
	Series            *SeriesLite            `json:"series,omitempty"`
	// when the user subscribed to the request's comments, only set when listing their subscriptions
	SubscribedAt   *time.Time                  `json:"subscribed_at,omitempty"`
	TitleGroup     TitleGroupLite              `json:"title_group"`
	TorrentRequest TorrentRequestHierarchyLite `json:"torrent_request"`
}
