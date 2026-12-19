package arcadia

type UserCreatedTorrentRequestComment struct {
	Content          string `json:"content"`
	TorrentRequestId int64  `json:"torrent_request_id"`
}
