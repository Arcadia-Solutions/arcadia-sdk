package arcadia

type GetTorrentActivities200Response struct {
	Data        PaginatedResultsTorrentActivityAndUser `json:"data"`
	SideEffects []SideEffect                           `json:"side_effects"`
}
