package arcadia

type TorrentStatsResponse struct {
	Data                      []TorrentStatsDataPoint              `json:"data"`
	Deletions                 []TorrentDeletionsStatsDataPoint     `json:"deletions"`
	TitleGroupsPerReleaseYear []TitleGroupsPerReleaseYearDataPoint `json:"title_groups_per_release_year"`
	// site wide, regardless of the selected period
	TotalSeedingSize int64 `json:"total_seeding_size"`
	UniqueUploaders  int64 `json:"unique_uploaders"`
}
