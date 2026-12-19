package arcadia

type MoveTorrentToEditionGroup struct {
	TargetEditionGroupId int32 `json:"target_edition_group_id"`
	TorrentId            int32 `json:"torrent_id"`
}
