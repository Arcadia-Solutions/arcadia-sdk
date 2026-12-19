package arcadia

import "time"

type UserEarnedBadge struct {
	AwardedAt   time.Time `json:"awarded_at"`
	AwardedById *int32    `json:"awarded_by_id,omitempty"`
	BadgeId     int32     `json:"badge_id"`
	Id          int32     `json:"id"`
	Note        *string   `json:"note,omitempty"`
	UserId      int32     `json:"user_id"`
}
