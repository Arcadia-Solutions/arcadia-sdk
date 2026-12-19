package arcadia

import "time"

type NotificationTorrentDeletion struct {
	DeletedAt            time.Time             `json:"deleted_at"`
	DeletionReason       TorrentDeletionReason `json:"deletion_reason"`
	ExtraInformation     *string               `json:"extra_information,omitempty"`
	ReadStatus           bool                  `json:"read_status"`
	ReplacementTorrentId *int32                `json:"replacement_torrent_id,omitempty"`
	TitleGroupName       string                `json:"title_group_name"`
	TorrentId            int32                 `json:"torrent_id"`
}
