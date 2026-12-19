package arcadia

type GetTorrentRequest200Response struct {
	Data        TorrentRequestAndAssociatedData `json:"data"`
	SideEffects []SideEffect                    `json:"side_effects"`
}
