package arcadia

import "time"

type PaginatedResultsBonusPointsLogResultsInner struct {
	Action    BonusPointsLogAction `json:"action"`
	Amount    int64                `json:"amount"`
	CreatedAt time.Time            `json:"created_at"`
	Details   *string              `json:"details,omitempty"`
	ItemId    *int64               `json:"item_id,omitempty"`
	UserId    int32                `json:"user_id"`
}
