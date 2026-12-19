package arcadia

type SearchTitleGroupInfo200Response struct {
	Data        []TitleGroupLite `json:"data"`
	SideEffects []SideEffect     `json:"side_effects"`
}
