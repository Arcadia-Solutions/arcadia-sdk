package arcadia

import "time"

type DonationSearchResult struct {
	Amount      float64        `json:"amount"`
	CreatedAt   time.Time      `json:"created_at"`
	CreatedBy   UserLiteAvatar `json:"created_by"`
	CreatedById int32          `json:"created_by_id"`
	DonatedAt   time.Time      `json:"donated_at"`
	DonatedBy   UserLiteAvatar `json:"donated_by"`
	DonatedById int32          `json:"donated_by_id"`
	Id          int64          `json:"id"`
	Note        *string        `json:"note,omitempty"`
}
