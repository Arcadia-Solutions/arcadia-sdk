package arcadia

// TitleGroupStatsResponse Aggregates over every title group of a single catalog, be it an artist, a series or a collage, without any period filter: unlike the torrent stats, these describe the catalog of that entry rather than its upload activity.
type TitleGroupStatsResponse struct {
	ContentTypes              []TitleGroupAttributeCountDataPoint  `json:"content_types"`
	TitleGroupsPerReleaseYear []TitleGroupsPerReleaseYearDataPoint `json:"title_groups_per_release_year"`
}
