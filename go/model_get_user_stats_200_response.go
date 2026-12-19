package arcadia

type GetUserStats200Response struct {
	Data        UserStatsResponse `json:"data"`
	SideEffects []SideEffect      `json:"side_effects"`
}
