package arcadia

type MarkTorrentDeletionsAsReadForm struct {
	TorrentIds []int32 `json:"torrent_ids"`
}
