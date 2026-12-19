package arcadia

import "time"

type SearchUnauthorizedAccessQuery struct {
	FromDate        time.Time                      `json:"from_date"`
	Page            int64                          `json:"page"`
	PageSize        int64                          `json:"page_size"`
	Permission      *UserPermission                `json:"permission,omitempty"`
	SortByColumn    UnauthorizedAccessSortByColumn `json:"sort_by_column"`
	SortByDirection OrderByDirection               `json:"sort_by_direction"`
	ToDate          time.Time                      `json:"to_date"`
	UserId          *int32                         `json:"user_id,omitempty"`
}
