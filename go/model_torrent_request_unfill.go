package arcadia

type TorrentRequestUnfill struct {
	Reason           string `json:"reason"`
	TorrentRequestId int64  `json:"torrent_request_id"`
}
