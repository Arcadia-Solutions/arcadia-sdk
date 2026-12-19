package arcadia

type GetWikiArticle200Response struct {
	Data        WikiArticleHierarchy `json:"data"`
	SideEffects []SideEffect         `json:"side_effects"`
}
