package arcadia

type SearchDonations200Response struct {
	Data        SearchDonationsResponse `json:"data"`
	SideEffects []SideEffect            `json:"side_effects"`
}
