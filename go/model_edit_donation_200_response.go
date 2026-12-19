package arcadia

type EditDonation200Response struct {
	Data        Donation     `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
