package arcadia

type TorrentToDelete struct {
	DeletionReason       TorrentDeletionReason `json:"deletion_reason"`
	ExtraInformation     *string               `json:"extra_information,omitempty"`
	Id                   int32                 `json:"id"`
	ReplacementTorrentId *int32                `json:"replacement_torrent_id,omitempty"`
}
