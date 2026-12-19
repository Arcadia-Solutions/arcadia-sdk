package arcadia

type UserBadgeManualAward struct {
	BadgeId int32   `json:"badge_id"`
	Note    *string `json:"note,omitempty"`
	UserId  int32   `json:"user_id"`
}
