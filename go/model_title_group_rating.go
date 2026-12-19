package arcadia

import "time"

// TitleGroupRating A user's rating (percentage from 0 to 100) of a title group, optionally explained by a BBCode comment. A user has at most one per title group.
type TitleGroupRating struct {
	Comment      *string   `json:"comment,omitempty"`
	CreatedAt    time.Time `json:"created_at"`
	Id           int64     `json:"id"`
	Rating       int32     `json:"rating"`
	TitleGroupId int32     `json:"title_group_id"`
	UpdatedAt    time.Time `json:"updated_at"`
	UserId       int32     `json:"user_id"`
}
