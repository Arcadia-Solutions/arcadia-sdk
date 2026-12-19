package arcadia

type ListUserBadges200Response struct {
	Data        []UserBadgeListItem `json:"data"`
	SideEffects []SideEffect        `json:"side_effects"`
}
