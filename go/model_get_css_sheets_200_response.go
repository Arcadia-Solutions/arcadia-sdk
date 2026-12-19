package arcadia

type GetCSSSheets200Response struct {
	Data        CssSheetsEnriched `json:"data"`
	SideEffects []SideEffect      `json:"side_effects"`
}
