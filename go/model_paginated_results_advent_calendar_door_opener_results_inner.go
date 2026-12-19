package arcadia

import "time"

type PaginatedResultsAdventCalendarDoorOpenerResultsInner struct {
	BonusPoints     int64          `json:"bonus_points"`
	DownloadRemoved int64          `json:"download_removed"`
	FreeleechTokens int32          `json:"freeleech_tokens"`
	Invitations     int32          `json:"invitations"`
	OpenedAt        time.Time      `json:"opened_at"`
	Upload          int64          `json:"upload"`
	User            UserLiteAvatar `json:"user"`
}
