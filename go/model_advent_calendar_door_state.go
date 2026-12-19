package arcadia

type AdventCalendarDoorState string

const (
	AdventCalendarDoorStateLocked   AdventCalendarDoorState = "locked"
	AdventCalendarDoorStateOpenable AdventCalendarDoorState = "openable"
	AdventCalendarDoorStateOpened   AdventCalendarDoorState = "opened"
	AdventCalendarDoorStateMissed   AdventCalendarDoorState = "missed"
)
