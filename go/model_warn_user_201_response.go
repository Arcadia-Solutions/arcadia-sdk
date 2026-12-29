package arcadia

type WarnUser201Response struct {
	Data        UserWarning  `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
