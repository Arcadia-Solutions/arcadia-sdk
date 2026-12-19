package arcadia

// UserCreatedAdventCalendarDoor Doors without an id are created, doors with an id are updated
type UserCreatedAdventCalendarDoor struct {
	BonusPointsDistribution     AdventCalendarRewardDistribution `json:"bonus_points_distribution"`
	BonusPointsMax              int64                            `json:"bonus_points_max"`
	BonusPointsMin              int64                            `json:"bonus_points_min"`
	DownloadRemovedDistribution AdventCalendarRewardDistribution `json:"download_removed_distribution"`
	DownloadRemovedMax          int64                            `json:"download_removed_max"`
	DownloadRemovedMin          int64                            `json:"download_removed_min"`
	DurationMinutes             int32                            `json:"duration_minutes"`
	FreeleechTokensDistribution AdventCalendarRewardDistribution `json:"freeleech_tokens_distribution"`
	FreeleechTokensMax          int64                            `json:"freeleech_tokens_max"`
	FreeleechTokensMin          int64                            `json:"freeleech_tokens_min"`
	ImageUrl                    *string                          `json:"image_url,omitempty"`
	InvitationsDistribution     AdventCalendarRewardDistribution `json:"invitations_distribution"`
	InvitationsMax              int64                            `json:"invitations_max"`
	InvitationsMin              int64                            `json:"invitations_min"`
	// shown above the passphrase input while the door can be opened
	LockedMessage      *string                          `json:"locked_message,omitempty"`
	Name               string                           `json:"name"`
	OpeningMessage     string                           `json:"opening_message"`
	Passphrase         *string                          `json:"passphrase,omitempty"`
	StaffNotes         string                           `json:"staff_notes"`
	UploadDistribution AdventCalendarRewardDistribution `json:"upload_distribution"`
	UploadMax          int64                            `json:"upload_max"`
	UploadMin          int64                            `json:"upload_min"`
	Id                 *int32                           `json:"id,omitempty"`
}
