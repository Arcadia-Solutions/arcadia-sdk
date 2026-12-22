package arcadia

import "time"

type NotificationHitAndRun struct {
	// when it was confirmed, or will be if the torrent is not seeded again until then
	ConfirmationAt time.Time `json:"confirmation_at"`
	// false when it is still pending
	Confirmed bool      `json:"confirmed"`
	CreatedAt time.Time `json:"created_at"`
	// in seconds
	MissingSeedTime int64  `json:"missing_seed_time"`
	ReadStatus      bool   `json:"read_status"`
	TitleGroupId    int32  `json:"title_group_id"`
	TitleGroupName  string `json:"title_group_name"`
	TorrentId       int32  `json:"torrent_id"`
}
