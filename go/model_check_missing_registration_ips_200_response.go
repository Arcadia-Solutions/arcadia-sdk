package arcadia

type CheckMissingRegistrationIps200Response struct {
	Data        CheckMissingRegistrationIpsResponse `json:"data"`
	SideEffects []SideEffect                        `json:"side_effects"`
}
