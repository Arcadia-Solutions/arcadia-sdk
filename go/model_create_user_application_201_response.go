package arcadia

type CreateUserApplication201Response struct {
	Data        UserApplication `json:"data"`
	SideEffects []SideEffect    `json:"side_effects"`
}
