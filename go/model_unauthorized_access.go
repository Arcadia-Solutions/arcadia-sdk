package arcadia

import "time"

type UnauthorizedAccess struct {
	CreatedAt         time.Time      `json:"created_at"`
	Id                int64          `json:"id"`
	MissingPermission UserPermission `json:"missing_permission"`
	Path              string         `json:"path"`
	User              UserLiteAvatar `json:"user"`
}
