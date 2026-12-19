package arcadia

import "time"

type AdventCalendarDoorForUser struct {
	EndsAt             time.Time                        `json:"ends_at"`
	Id                 int32                            `json:"id"`
	ImageUrl           *string                          `json:"image_url,omitempty"`
	LockedMessage      *string                          `json:"locked_message,omitempty"`
	Name               string                           `json:"name"`
	OpenableUntil      time.Time                        `json:"openable_until"`
	Opening            *AdventCalendarDoorOpeningResult `json:"opening,omitempty"`
	Position           int32                            `json:"position"`
	RequiresPassphrase bool                             `json:"requires_passphrase"`
	StartsAt           time.Time                        `json:"starts_at"`
	State              AdventCalendarDoorState          `json:"state"`
}
