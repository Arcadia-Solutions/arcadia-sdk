package arcadia

type CreateTorrentRequestComment201Response struct {
	Data        TorrentRequestComment `json:"data"`
	SideEffects []SideEffect          `json:"side_effects"`
}
