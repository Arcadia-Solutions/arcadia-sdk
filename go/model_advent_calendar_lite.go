package arcadia

import "time"

type AdventCalendarLite struct {
	DoorCount            int64     `json:"door_count"`
	Id                   int32     `json:"id"`
	Name                 string    `json:"name"`
	Published            bool      `json:"published"`
	StartsAt             time.Time `json:"starts_at"`
	TotalDurationMinutes int64     `json:"total_duration_minutes"`
}
