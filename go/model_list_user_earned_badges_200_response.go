package arcadia

type ListUserEarnedBadges200Response struct {
	Data        UserEarnedBadges `json:"data"`
	SideEffects []SideEffect     `json:"side_effects"`
}
