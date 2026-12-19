package arcadia

type GetUserPermissions200Response struct {
	Data        []UserPermission `json:"data"`
	SideEffects []SideEffect     `json:"side_effects"`
}
