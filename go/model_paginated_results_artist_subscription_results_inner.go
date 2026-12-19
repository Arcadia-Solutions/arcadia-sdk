package arcadia

import "time"

type PaginatedResultsArtistSubscriptionResultsInner struct {
	Aliases      []string  `json:"aliases"`
	Id           int64     `json:"id"`
	Name         string    `json:"name"`
	Pictures     []string  `json:"pictures"`
	SubscribedAt time.Time `json:"subscribed_at"`
}
