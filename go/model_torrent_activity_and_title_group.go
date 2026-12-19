package arcadia

type TorrentActivityAndTitleGroup struct {
	TitleGroup      TitleGroupHierarchyLite `json:"title_group"`
	TorrentActivity TorrentActivity         `json:"torrent_activity"`
}
