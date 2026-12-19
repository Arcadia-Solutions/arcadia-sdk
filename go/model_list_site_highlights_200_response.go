package arcadia

type ListSiteHighlights200Response struct {
	Data        []SiteHighlight `json:"data"`
	SideEffects []SideEffect    `json:"side_effects"`
}
