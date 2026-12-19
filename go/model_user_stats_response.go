package arcadia

type UserStatsResponse struct {
	// users repartition per country, from their registration ip
	Countries []CountryStatsDataPoint `json:"countries"`
	// registrations per period
	Data []UserStatsDataPoint `json:"data"`
	// users that registered during the period
	NewUsers int64 `json:"new_users"`
	// torrent clients repartition
	TorrentClients []TorrentClientStatsDataPoint `json:"torrent_clients"`
}
