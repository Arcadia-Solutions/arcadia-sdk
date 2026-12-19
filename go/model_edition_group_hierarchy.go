package arcadia

import "time"

type EditionGroupHierarchy struct {
	Covers                   []string            `json:"covers"`
	CreatedAt                time.Time           `json:"created_at"`
	CreatedById              int32               `json:"created_by_id"`
	Description              *string             `json:"description,omitempty"`
	Details                  EditionGroupDetails `json:"details"`
	Distributor              *string             `json:"distributor,omitempty"`
	ExternalLinks            []string            `json:"external_links"`
	Id                       int32               `json:"id"`
	Name                     *string             `json:"name,omitempty"`
	ReleaseDate              *string             `json:"release_date"`
	ReleaseDateOnlyYearKnown bool                `json:"release_date_only_year_known"`
	Source                   *Source             `json:"source,omitempty"`
	TitleGroupId             int32               `json:"title_group_id"`
	Torrents                 []TorrentHierarchy  `json:"torrents"`
	UpdatedAt                time.Time           `json:"updated_at"`
}
