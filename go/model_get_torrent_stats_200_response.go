package arcadia

type GetTorrentStats200Response struct {
	Data        TorrentStatsResponse `json:"data"`
	SideEffects []SideEffect         `json:"side_effects"`
}
