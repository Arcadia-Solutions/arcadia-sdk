package arcadia

type GetUserTorrentActivities200Response struct {
	Data        PaginatedResultsTorrentActivityAndTitleGroup `json:"data"`
	SideEffects []SideEffect                                 `json:"side_effects"`
}
