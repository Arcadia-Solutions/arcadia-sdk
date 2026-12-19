package arcadia

type CreateTorrentReport200Response struct {
	Data        TorrentReport `json:"data"`
	SideEffects []SideEffect  `json:"side_effects"`
}
