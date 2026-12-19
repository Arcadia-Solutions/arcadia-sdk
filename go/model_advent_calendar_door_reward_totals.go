package arcadia

// AdventCalendarDoorRewardTotals sums of the rewards granted by every opening of a door
type AdventCalendarDoorRewardTotals struct {
	BonusPoints     int64 `json:"bonus_points"`
	DownloadRemoved int64 `json:"download_removed"`
	FreeleechTokens int64 `json:"freeleech_tokens"`
	Invitations     int64 `json:"invitations"`
	Upload          int64 `json:"upload"`
}
