package arcadia

type GetTopTitleGroups200Response struct {
	Data        []TopTitleGroup `json:"data"`
	SideEffects []SideEffect    `json:"side_effects"`
}
