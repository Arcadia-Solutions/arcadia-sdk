package arcadia

type PaginatedResultsTorrentActivityAndTitleGroupResultsInner struct {
	TitleGroup      TitleGroupHierarchyLite `json:"title_group"`
	TorrentActivity TorrentActivity         `json:"torrent_activity"`
}
