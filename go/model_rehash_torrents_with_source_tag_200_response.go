package arcadia

type RehashTorrentsWithSourceTag200Response struct {
	Data        RehashTorrentsResponse `json:"data"`
	SideEffects []SideEffect           `json:"side_effects"`
}
