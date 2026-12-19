package arcadia

import "time"

type UserBadge struct {
	BadgeType               UserBadgeType      `json:"badge_type"`
	CategoryId              int32              `json:"category_id"`
	CreatedAt               time.Time          `json:"created_at"`
	CreatedById             int32              `json:"created_by_id"`
	Criteria                *UserBadgeCriteria `json:"criteria,omitempty"`
	Description             string             `json:"description"`
	Id                      int32              `json:"id"`
	ImageUrl                string             `json:"image_url"`
	IsSecret                bool               `json:"is_secret"`
	Name                    string             `json:"name"`
	RevokeWhenCriteriaUnmet bool               `json:"revoke_when_criteria_unmet"`
	SortOrder               int32              `json:"sort_order"`
}
