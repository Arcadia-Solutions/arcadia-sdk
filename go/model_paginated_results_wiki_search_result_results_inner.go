package arcadia

import "time"

type PaginatedResultsWikiSearchResultResultsInner struct {
	CreatedAt time.Time `json:"created_at"`
	Id        int64     `json:"id"`
	Title     string    `json:"title"`
	UpdatedAt time.Time `json:"updated_at"`
}
