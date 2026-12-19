package arcadia

type GetExternalSourceData200Response struct {
	Data        ExternalDBData `json:"data"`
	SideEffects []SideEffect   `json:"side_effects"`
}
