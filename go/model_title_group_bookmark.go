package arcadia

import "time"

type TitleGroupBookmark struct {
	CreatedAt    time.Time `json:"created_at"`
	Description  *string   `json:"description,omitempty"`
	Id           int64     `json:"id"`
	TitleGroupId int32     `json:"title_group_id"`
	UserId       int32     `json:"user_id"`
}
