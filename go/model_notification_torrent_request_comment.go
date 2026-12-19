package arcadia

import "time"

type NotificationTorrentRequestComment struct {
	CreatedAt               time.Time `json:"created_at"`
	Id                      int64     `json:"id"`
	ReadStatus              bool      `json:"read_status"`
	TitleGroupName          string    `json:"title_group_name"`
	TorrentRequestCommentId int64     `json:"torrent_request_comment_id"`
	TorrentRequestId        int64     `json:"torrent_request_id"`
}
