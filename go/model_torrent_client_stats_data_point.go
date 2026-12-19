package arcadia

type TorrentClientStatsDataPoint struct {
	Client string `json:"client"`
	Count  int64  `json:"count"`
}
