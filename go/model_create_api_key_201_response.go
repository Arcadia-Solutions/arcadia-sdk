package arcadia

type CreateAPIKey201Response struct {
	Data        CreatedAPIKey `json:"data"`
	SideEffects []SideEffect  `json:"side_effects"`
}
