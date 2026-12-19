package arcadia

type SearchCollagesLite200Response struct {
	Data        []CollageLite `json:"data"`
	SideEffects []SideEffect  `json:"side_effects"`
}
