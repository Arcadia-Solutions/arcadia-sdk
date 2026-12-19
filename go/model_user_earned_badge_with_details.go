package arcadia

import "time"

type UserEarnedBadgeWithDetails struct {
	AwardedAt        time.Time     `json:"awarded_at"`
	AwardedById      *int32        `json:"awarded_by_id,omitempty"`
	BadgeCategoryId  int32         `json:"badge_category_id"`
	BadgeDescription string        `json:"badge_description"`
	BadgeId          int32         `json:"badge_id"`
	BadgeImageUrl    string        `json:"badge_image_url"`
	BadgeIsSecret    bool          `json:"badge_is_secret"`
	BadgeName        string        `json:"badge_name"`
	BadgeType        UserBadgeType `json:"badge_type"`
	Id               int32         `json:"id"`
	Note             *string       `json:"note,omitempty"`
	UserId           int32         `json:"user_id"`
}
