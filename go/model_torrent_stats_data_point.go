package arcadia

import "time"

type TorrentStatsDataPoint struct {
	AttributeValue *string `json:"attribute_value,omitempty"`
	// uploads
	Count  int64     `json:"count"`
	Period time.Time `json:"period"`
	// sum of the sizes of the snatched torrents
	SnatchedSize int64 `json:"snatched_size"`
	Snatches     int64 `json:"snatches"`
	TotalSize    int64 `json:"total_size"`
}
