package arcadia

import "time"

type PaginatedResultsArtistSearchResultResultsInner struct {
	Aliases           []string  `json:"aliases"`
	CreatedAt         time.Time `json:"created_at"`
	CreatedById       int32     `json:"created_by_id"`
	Id                int64     `json:"id"`
	Name              string    `json:"name"`
	Pictures          []string  `json:"pictures"`
	TitleGroupsAmount int32     `json:"title_groups_amount"`
}
