package arcadia

import "time"

type TorrentRequestUnfillHierarchy struct {
	FilledAt          time.Time `json:"filled_at"`
	FilledByTorrentId int32     `json:"filled_by_torrent_id"`
	FilledByUser      UserLite  `json:"filled_by_user"`
	Id                int64     `json:"id"`
	Reason            string    `json:"reason"`
	UnfilledAt        time.Time `json:"unfilled_at"`
	UnfilledBy        UserLite  `json:"unfilled_by"`
}
