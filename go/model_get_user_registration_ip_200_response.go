package arcadia

type GetUserRegistrationIp200Response struct {
	Data        UserRegistrationIp `json:"data"`
	SideEffects []SideEffect       `json:"side_effects"`
}
