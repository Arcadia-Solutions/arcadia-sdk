package arcadia

import "time"

type NotificationCollage struct {
	CollageId      int64     `json:"collage_id"`
	CollageName    string    `json:"collage_name"`
	CreatedAt      time.Time `json:"created_at"`
	Id             int64     `json:"id"`
	ReadStatus     bool      `json:"read_status"`
	TitleGroupId   int32     `json:"title_group_id"`
	TitleGroupName string    `json:"title_group_name"`
}
