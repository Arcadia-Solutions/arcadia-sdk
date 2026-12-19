package arcadia

import "time"

type SeriesSearchResult struct {
	Banners           []string  `json:"banners,omitempty"`
	Covers            []string  `json:"covers"`
	CreatedAt         time.Time `json:"created_at"`
	CreatedById       int32     `json:"created_by_id"`
	Id                int64     `json:"id"`
	Name              string    `json:"name"`
	Tags              []string  `json:"tags"`
	TitleGroupsAmount int64     `json:"title_groups_amount"`
}
