package arcadia

type CreateTorrentRequest201Response struct {
	Data        TorrentRequest `json:"data"`
	SideEffects []SideEffect   `json:"side_effects"`
}
