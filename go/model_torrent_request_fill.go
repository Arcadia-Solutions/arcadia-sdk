package arcadia

type TorrentRequestFill struct {
	TorrentId        int32 `json:"torrent_id"`
	TorrentRequestId int64 `json:"torrent_request_id"`
}
