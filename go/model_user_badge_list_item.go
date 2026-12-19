package arcadia

import "time"

type UserBadgeListItem struct {
	BadgeType               *UserBadgeType     `json:"badge_type,omitempty"`
	CategoryId              *int32             `json:"category_id,omitempty"`
	CreatedAt               *time.Time         `json:"created_at,omitempty"`
	CreatedById             *int32             `json:"created_by_id,omitempty"`
	Criteria                *UserBadgeCriteria `json:"criteria,omitempty"`
	Description             *string            `json:"description,omitempty"`
	Id                      int32              `json:"id"`
	ImageUrl                *string            `json:"image_url,omitempty"`
	IsSecret                bool               `json:"is_secret"`
	Name                    *string            `json:"name,omitempty"`
	RevokeWhenCriteriaUnmet *bool              `json:"revoke_when_criteria_unmet,omitempty"`
	SortOrder               *int32             `json:"sort_order,omitempty"`
}
