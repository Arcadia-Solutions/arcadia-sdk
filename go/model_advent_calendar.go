package arcadia

import "time"

type AdventCalendar struct {
	ButtonText            string                          `json:"button_text"`
	CreatedAt             time.Time                       `json:"created_at"`
	CreatedById           int32                           `json:"created_by_id"`
	Doors                 []AdventCalendarDoor            `json:"doors"`
	Id                    int32                           `json:"id"`
	LateOpeningGraceHours int32                           `json:"late_opening_grace_hours"`
	LateOpeningPolicy     AdventCalendarLateOpeningPolicy `json:"late_opening_policy"`
	Name                  string                          `json:"name"`
	Published             bool                            `json:"published"`
	StaffNotes            string                          `json:"staff_notes"`
	StartsAt              time.Time                       `json:"starts_at"`
	TopMessage            string                          `json:"top_message"`
}
