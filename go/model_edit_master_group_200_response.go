package arcadia

type EditMasterGroup200Response struct {
	Data        MasterGroup  `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
