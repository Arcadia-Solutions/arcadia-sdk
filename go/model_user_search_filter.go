package arcadia

import "time"

// UserSearchFilter The criteria selecting users, shared by the user search and the actions applied to every user matching it.
type UserSearchFilter struct {
	HideBanned       bool                     `json:"hide_banned"`
	Permissions      []UserPermission         `json:"permissions,omitempty"`
	PermissionsMatch *UserPermissionMatchMode `json:"permissions_match,omitempty"`
	RegisteredAfter  *time.Time               `json:"registered_after,omitempty"`
	RegisteredBefore *time.Time               `json:"registered_before,omitempty"`
	Username         *string                  `json:"username,omitempty"`
}
