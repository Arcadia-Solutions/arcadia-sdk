package arcadia

import "time"

type Artist struct {
	Aliases             []string  `json:"aliases"`
	CreatedAt           time.Time `json:"created_at"`
	CreatedById         int32     `json:"created_by_id"`
	Description         string    `json:"description"`
	EditionGroupsAmount int32     `json:"edition_groups_amount"`
	ExternalLinks       []string  `json:"external_links"`
	Id                  int64     `json:"id"`
	LeechersAmount      int32     `json:"leechers_amount"`
	Name                string    `json:"name"`
	Pictures            []string  `json:"pictures"`
	SeedersAmount       int32     `json:"seeders_amount"`
	SnatchesAmount      int32     `json:"snatches_amount"`
	TitleGroupsAmount   int32     `json:"title_groups_amount"`
	TorrentsAmount      int32     `json:"torrents_amount"`
	TotalSize           int64     `json:"total_size"`
}
