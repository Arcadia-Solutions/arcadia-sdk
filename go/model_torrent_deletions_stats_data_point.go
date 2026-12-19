package arcadia

import "time"

type TorrentDeletionsStatsDataPoint struct {
	Count     int64     `json:"count"`
	Duplicate int64     `json:"duplicate"`
	Other     int64     `json:"other"`
	Period    time.Time `json:"period"`
	Trumped   int64     `json:"trumped"`
}
