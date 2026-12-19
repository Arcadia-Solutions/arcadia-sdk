package arcadia

type CheckUserRegistrationIp200Response struct {
	Data        IpCheck      `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
