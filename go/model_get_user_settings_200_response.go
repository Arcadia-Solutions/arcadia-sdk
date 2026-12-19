package arcadia

type GetUserSettings200Response struct {
	Data        UserSettingsResponse `json:"data"`
	SideEffects []SideEffect         `json:"side_effects"`
}
