package arcadia

type GetTorrentActivitiesOverview200Response struct {
	Data        TorrentActivitiesOverview `json:"data"`
	SideEffects []SideEffect              `json:"side_effects"`
}
