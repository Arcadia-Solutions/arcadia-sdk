package arcadia

type ListAdventCalendars200Response struct {
	Data        []AdventCalendarLite `json:"data"`
	SideEffects []SideEffect         `json:"side_effects"`
}
