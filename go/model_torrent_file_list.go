package arcadia

type TorrentFileList struct {
	Files        []TorrentFileEntry `json:"files"`
	ParentFolder string             `json:"parent_folder"`
}
