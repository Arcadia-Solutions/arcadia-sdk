package arcadia

import "time"

type TorrentRequestComment struct {
	Content          string    `json:"content"`
	CreatedAt        time.Time `json:"created_at"`
	CreatedById      int32     `json:"created_by_id"`
	Id               int64     `json:"id"`
	TorrentRequestId int64     `json:"torrent_request_id"`
	UpdatedAt        time.Time `json:"updated_at"`
}
