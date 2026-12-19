package arcadia

type UserCreatedTorrentReport struct {
	Description       string `json:"description"`
	ReportedTorrentId int32  `json:"reported_torrent_id"`
}
