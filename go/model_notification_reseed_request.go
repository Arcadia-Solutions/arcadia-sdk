package arcadia

import "time"

type NotificationReseedRequest struct {
	CreatedAt time.Time `json:"created_at"`
	// True once the recipient has marked every request for this torrent as read.
	ReadStatus bool `json:"read_status"`
	// Every user who has requested a reseed for this torrent (one line per torrent).
	RequestedBy    []UserLite `json:"requested_by"`
	TitleGroupId   int32      `json:"title_group_id"`
	TitleGroupName string     `json:"title_group_name"`
	TorrentId      int32      `json:"torrent_id"`
}
