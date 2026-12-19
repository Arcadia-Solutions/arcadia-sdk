package arcadia

type AdventCalendarLateOpeningPolicy string

const (
	AdventCalendarLateOpeningPolicyDuringDoorWindow AdventCalendarLateOpeningPolicy = "during_door_window"
	AdventCalendarLateOpeningPolicyGracePeriod      AdventCalendarLateOpeningPolicy = "grace_period"
	AdventCalendarLateOpeningPolicyUntilEventEnd    AdventCalendarLateOpeningPolicy = "until_event_end"
)
