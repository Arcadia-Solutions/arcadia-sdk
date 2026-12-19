package arcadia

import "time"

type TorrentRequestCommentHierarchy struct {
	Content          string         `json:"content"`
	CreatedAt        time.Time      `json:"created_at"`
	CreatedBy        UserLiteAvatar `json:"created_by"`
	CreatedById      int32          `json:"created_by_id"`
	Id               int64          `json:"id"`
	TorrentRequestId int64          `json:"torrent_request_id"`
	UpdatedAt        time.Time      `json:"updated_at"`
}
