package arcadia

import "time"

// UserCreatedAdventCalendar Used to create and to edit a calendar, the doors' positions are their index in the list
type UserCreatedAdventCalendar struct {
	ButtonText            string                          `json:"button_text"`
	Doors                 []UserCreatedAdventCalendarDoor `json:"doors"`
	LateOpeningGraceHours int32                           `json:"late_opening_grace_hours"`
	LateOpeningPolicy     AdventCalendarLateOpeningPolicy `json:"late_opening_policy"`
	Name                  string                          `json:"name"`
	Published             bool                            `json:"published"`
	StaffNotes            string                          `json:"staff_notes"`
	StartsAt              time.Time                       `json:"starts_at"`
	TopMessage            string                          `json:"top_message"`
}
