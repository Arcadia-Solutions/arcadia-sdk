package arcadia

type GetTitleGroup200Response struct {
	Data        TitleGroupAndAssociatedData `json:"data"`
	SideEffects []SideEffect                `json:"side_effects"`
}
