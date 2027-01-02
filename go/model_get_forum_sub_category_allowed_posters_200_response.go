package arcadia

type GetForumSubCategoryAllowedPosters200Response struct {
	Data        []UserLite   `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
