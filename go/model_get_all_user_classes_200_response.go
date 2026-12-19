package arcadia

type GetAllUserClasses200Response struct {
	Data        []UserClass  `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
