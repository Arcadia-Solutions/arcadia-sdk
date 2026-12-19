package arcadia

import "time"

type TorrentReport struct {
	Description       string    `json:"description"`
	Id                int64     `json:"id"`
	ReportedAt        time.Time `json:"reported_at"`
	ReportedBy        UserLite  `json:"reported_by"`
	ReportedTorrentId int32     `json:"reported_torrent_id"`
}
