package arcadia

type GetTopTorrent200Response struct {
	Data        PaginatedResultsTorrentHierarchyLite `json:"data"`
	SideEffects []SideEffect                         `json:"side_effects"`
}
