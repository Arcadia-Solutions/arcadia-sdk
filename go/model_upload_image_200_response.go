package arcadia

type UploadImage200Response struct {
	Data        UploadImageResponse `json:"data"`
	SideEffects []SideEffect        `json:"side_effects"`
}
