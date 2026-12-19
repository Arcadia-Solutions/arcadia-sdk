package arcadia

type SearchTorrentRequests200Response struct {
	Data        PaginatedResultsTorrentRequestWithTitleGroupLite `json:"data"`
	SideEffects []SideEffect                                     `json:"side_effects"`
}
