package arcadia

type EditionGroupHierarchyLite struct {
	Covers                   []string               `json:"covers"`
	Details                  EditionGroupDetails    `json:"details"`
	Distributor              *string                `json:"distributor,omitempty"`
	Id                       int32                  `json:"id"`
	Name                     *string                `json:"name,omitempty"`
	ReleaseDate              *string                `json:"release_date"`
	ReleaseDateOnlyYearKnown bool                   `json:"release_date_only_year_known"`
	Source                   *Source                `json:"source,omitempty"`
	TitleGroupId             int32                  `json:"title_group_id"`
	Torrents                 []TorrentHierarchyLite `json:"torrents"`
}
