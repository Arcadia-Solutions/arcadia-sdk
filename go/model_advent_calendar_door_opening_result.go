package arcadia

type AdventCalendarDoorOpeningResult struct {
	BonusPoints     int64  `json:"bonus_points"`
	DownloadRemoved int64  `json:"download_removed"`
	FreeleechTokens int32  `json:"freeleech_tokens"`
	Invitations     int32  `json:"invitations"`
	OpeningMessage  string `json:"opening_message"`
	Upload          int64  `json:"upload"`
}
