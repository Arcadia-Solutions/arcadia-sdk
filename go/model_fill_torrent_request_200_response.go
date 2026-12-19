package arcadia

type FillTorrentRequest200Response struct {
	Data        TorrentRequestFillResponse `json:"data"`
	SideEffects []SideEffect               `json:"side_effects"`
}
