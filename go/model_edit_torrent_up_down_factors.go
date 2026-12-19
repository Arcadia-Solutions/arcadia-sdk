package arcadia

type EditTorrentUpDownFactors struct {
	DownloadFactor int32 `json:"download_factor"`
	TorrentId      int32 `json:"torrent_id"`
	UploadFactor   int32 `json:"upload_factor"`
}
