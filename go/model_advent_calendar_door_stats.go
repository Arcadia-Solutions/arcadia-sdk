package arcadia

type AdventCalendarDoorStats struct {
	Openers PaginatedResultsAdventCalendarDoorOpener `json:"openers"`
	// amount of users who opened the door, regardless of the username filter
	OpeningCount int64                          `json:"opening_count"`
	RewardTotals AdventCalendarDoorRewardTotals `json:"reward_totals"`
}
