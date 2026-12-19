package arcadia

type CountryStatsDataPoint struct {
	Count int64 `json:"count"`
	// ISO 3166-1 alpha-2
	CountryCode string `json:"country_code"`
}
