package arcadia

type FetchMissingPublicRatings200Response struct {
	Data        FetchMissingPublicRatingsResponse `json:"data"`
	SideEffects []SideEffect                      `json:"side_effects"`
}
