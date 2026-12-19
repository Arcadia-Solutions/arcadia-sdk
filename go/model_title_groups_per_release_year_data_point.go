package arcadia

type TitleGroupsPerReleaseYearDataPoint struct {
	Count int64 `json:"count"`
	// null when the title group has no release date
	Year *int32 `json:"year,omitempty"`
}
