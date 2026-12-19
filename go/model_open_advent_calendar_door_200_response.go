package arcadia

type OpenAdventCalendarDoor200Response struct {
	Data        AdventCalendarDoorOpeningResult `json:"data"`
	SideEffects []SideEffect                    `json:"side_effects"`
}
