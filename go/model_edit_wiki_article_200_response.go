package arcadia

type EditWikiArticle200Response struct {
	Data        WikiArticle  `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
