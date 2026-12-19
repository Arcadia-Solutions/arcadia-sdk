package arcadia

import "time"

// PublicRating A title group's rating on an external website, on the scale of that website.
type PublicRating struct {
	CollectedAt  time.Time `json:"collected_at"`
	ExternalLink string    `json:"external_link"`
	// the average rating, on the scale of the website
	Rating float64 `json:"rating"`
	Votes  int64   `json:"votes"`
}
