package arcadia

type GetAdventCalendarDoorStats200Response struct {
	Data        AdventCalendarDoorStats `json:"data"`
	SideEffects []SideEffect            `json:"side_effects"`
}
