package arcadia

type GetUploadInformation200Response struct {
	Data        UploadInformation `json:"data"`
	SideEffects []SideEffect      `json:"side_effects"`
}
