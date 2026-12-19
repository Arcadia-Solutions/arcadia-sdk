package arcadia

import "time"

type EditedDonation struct {
	Amount      float64   `json:"amount"`
	DonatedAt   time.Time `json:"donated_at"`
	DonatedById int32     `json:"donated_by_id"`
	Id          int64     `json:"id"`
	Note        *string   `json:"note,omitempty"`
}
