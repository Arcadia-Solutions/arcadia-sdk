package arcadia

import "time"

type Donation struct {
	Amount      float64   `json:"amount"`
	CreatedAt   time.Time `json:"created_at"`
	CreatedById int32     `json:"created_by_id"`
	DonatedAt   time.Time `json:"donated_at"`
	DonatedById int32     `json:"donated_by_id"`
	Id          int64     `json:"id"`
	Note        *string   `json:"note,omitempty"`
}
