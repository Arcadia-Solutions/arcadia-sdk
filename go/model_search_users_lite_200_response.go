package arcadia

type SearchUsersLite200Response struct {
	Data        []UserLite   `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
