package arcadia

type CreateMasterGroup200Response struct {
	Data        MasterGroup  `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
