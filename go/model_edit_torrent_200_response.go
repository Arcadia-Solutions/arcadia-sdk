package arcadia

type EditTorrent200Response struct {
	Data        Torrent      `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
