package arcadia

// ScrapedPublicRating A rating returned by an external source plugin along with the title.
type ScrapedPublicRating struct {
	// one of the title group's `external_links`, as cleaned by the plugin
	ExternalLink string  `json:"external_link"`
	Rating       float64 `json:"rating"`
	Votes        int64   `json:"votes"`
}
