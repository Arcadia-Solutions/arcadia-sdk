package arcadia

import "time"

type NotificationAnnounceError struct {
	ErrorCode   AnnounceErrorCode `json:"error_code"`
	FirstSeenAt time.Time         `json:"first_seen_at"`
	// hex encoded
	InfoHash       string    `json:"info_hash"`
	LastSeenAt     time.Time `json:"last_seen_at"`
	Occurrences    int64     `json:"occurrences"`
	TitleGroupId   *int32    `json:"title_group_id,omitempty"`
	TitleGroupName *string   `json:"title_group_name,omitempty"`
	// None when the info_hash is not known by the tracker
	TorrentId *int32 `json:"torrent_id,omitempty"`
}
