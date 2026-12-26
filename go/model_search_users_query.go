package arcadia

import "time"

type SearchUsersQuery struct {
	HideBanned       bool                     `json:"hide_banned"`
	Permissions      []UserPermission         `json:"permissions,omitempty"`
	PermissionsMatch *UserPermissionMatchMode `json:"permissions_match,omitempty"`
	RegisteredAfter  *time.Time               `json:"registered_after,omitempty"`
	RegisteredBefore *time.Time               `json:"registered_before,omitempty"`
	Username         *string                  `json:"username,omitempty"`
	OrderBy          UserSearchOrderBy        `json:"order_by"`
	OrderByDirection OrderByDirection         `json:"order_by_direction"`
	Page             int32                    `json:"page"`
	PageSize         int32                    `json:"page_size"`
}
