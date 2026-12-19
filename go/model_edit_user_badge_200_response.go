package arcadia

type EditUserBadge200Response struct {
	Data        UserBadge    `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
