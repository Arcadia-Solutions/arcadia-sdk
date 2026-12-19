package arcadia

type CreateTorrentRequest200Response struct {
	Data        TorrentRequest `json:"data"`
	SideEffects []SideEffect   `json:"side_effects"`
}
