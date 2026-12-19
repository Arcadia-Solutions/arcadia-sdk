package arcadia

import "time"

type SearchDonationsQuery struct {
	CreatedById      *int32            `json:"created_by_id,omitempty"`
	DonatedAtEnd     *time.Time        `json:"donated_at_end,omitempty"`
	DonatedAtStart   *time.Time        `json:"donated_at_start,omitempty"`
	DonatedById      *int32            `json:"donated_by_id,omitempty"`
	MaxAmount        *float64          `json:"max_amount,omitempty"`
	MinAmount        *float64          `json:"min_amount,omitempty"`
	OrderByColumn    *DonationOrderBy  `json:"order_by_column,omitempty"`
	OrderByDirection *OrderByDirection `json:"order_by_direction,omitempty"`
	Page             int32             `json:"page"`
	PageSize         int32             `json:"page_size"`
}
