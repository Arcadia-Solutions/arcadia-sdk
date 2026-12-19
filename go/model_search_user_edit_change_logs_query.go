package arcadia

type SearchUserEditChangeLogsQuery struct {
	ItemType        *string                       `json:"item_type,omitempty"`
	Page            int64                         `json:"page"`
	PageSize        int64                         `json:"page_size"`
	SortByColumn    UserEditChangeLogSortByColumn `json:"sort_by_column"`
	SortByDirection OrderByDirection              `json:"sort_by_direction"`
	UserId          *int32                        `json:"user_id,omitempty"`
}
