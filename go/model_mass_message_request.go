package arcadia

import "time"

// MassMessageRequest A private message to send to every user matching the search filter.
type MassMessageRequest struct {
	HideBanned       bool                     `json:"hide_banned"`
	Permissions      []UserPermission         `json:"permissions,omitempty"`
	PermissionsMatch *UserPermissionMatchMode `json:"permissions_match,omitempty"`
	RegisteredAfter  *time.Time               `json:"registered_after,omitempty"`
	RegisteredBefore *time.Time               `json:"registered_before,omitempty"`
	Username         *string                  `json:"username,omitempty"`
	Message          string                   `json:"message"`
	Subject          string                   `json:"subject"`
}
