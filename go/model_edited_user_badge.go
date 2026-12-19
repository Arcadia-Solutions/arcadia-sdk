package arcadia

type EditedUserBadge struct {
	BadgeType               UserBadgeType      `json:"badge_type"`
	CategoryId              int32              `json:"category_id"`
	Criteria                *UserBadgeCriteria `json:"criteria,omitempty"`
	Description             string             `json:"description"`
	Id                      int32              `json:"id"`
	ImageUrl                string             `json:"image_url"`
	IsSecret                bool               `json:"is_secret"`
	Name                    string             `json:"name"`
	RevokeWhenCriteriaUnmet bool               `json:"revoke_when_criteria_unmet"`
}
