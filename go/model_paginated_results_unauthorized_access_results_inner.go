package arcadia

import "time"

type PaginatedResultsUnauthorizedAccessResultsInner struct {
	CreatedAt         time.Time      `json:"created_at"`
	Id                int64          `json:"id"`
	MissingPermission UserPermission `json:"missing_permission"`
	Path              string         `json:"path"`
	User              UserLiteAvatar `json:"user"`
}
