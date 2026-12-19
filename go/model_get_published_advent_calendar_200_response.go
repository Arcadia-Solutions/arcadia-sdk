package arcadia

type GetPublishedAdventCalendar200Response struct {
	Data        PublishedAdventCalendar `json:"data"`
	SideEffects []SideEffect            `json:"side_effects"`
}
