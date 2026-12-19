package arcadia

type ListUserBadgeCategories200Response struct {
	Data        []UserBadgeCategory `json:"data"`
	SideEffects []SideEffect        `json:"side_effects"`
}
