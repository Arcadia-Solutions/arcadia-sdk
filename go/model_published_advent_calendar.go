package arcadia

import "time"

type PublishedAdventCalendar struct {
	Doors      []AdventCalendarDoorForUser `json:"doors"`
	EndsAt     time.Time                   `json:"ends_at"`
	Id         int32                       `json:"id"`
	Name       string                      `json:"name"`
	StartsAt   time.Time                   `json:"starts_at"`
	TopMessage string                      `json:"top_message"`
}
