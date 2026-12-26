package arcadia

import "time"

// MassGiftRequest A gift to send to every user matching the search filter. The amounts are what each of them receives.
type MassGiftRequest struct {
	HideBanned       bool                     `json:"hide_banned"`
	Permissions      []UserPermission         `json:"permissions,omitempty"`
	PermissionsMatch *UserPermissionMatchMode `json:"permissions_match,omitempty"`
	RegisteredAfter  *time.Time               `json:"registered_after,omitempty"`
	RegisteredBefore *time.Time               `json:"registered_before,omitempty"`
	Username         *string                  `json:"username,omitempty"`
	BonusPoints      int64                    `json:"bonus_points"`
	FreeleechTokens  int32                    `json:"freeleech_tokens"`
	Message          string                   `json:"message"`
}
