package arcadia

import "time"

type UserCreatedDonation struct {
	Amount      float64    `json:"amount"`
	DonatedAt   *time.Time `json:"donated_at,omitempty"`
	DonatedById int32      `json:"donated_by_id"`
	Note        *string    `json:"note,omitempty"`
}
