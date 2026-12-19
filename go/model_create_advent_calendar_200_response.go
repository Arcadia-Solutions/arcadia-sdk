package arcadia

type CreateAdventCalendar200Response struct {
	Data        AdventCalendar `json:"data"`
	SideEffects []SideEffect   `json:"side_effects"`
}
