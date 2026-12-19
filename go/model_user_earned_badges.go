package arcadia

type UserEarnedBadges struct {
	EarnedBadges []UserEarnedBadgeWithDetails `json:"earned_badges"`
	User         UserLite                     `json:"user"`
}
