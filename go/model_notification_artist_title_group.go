package arcadia

import "time"

type NotificationArtistTitleGroup struct {
	ArtistId       int64     `json:"artist_id"`
	ArtistName     string    `json:"artist_name"`
	CreatedAt      time.Time `json:"created_at"`
	Id             int64     `json:"id"`
	ReadStatus     bool      `json:"read_status"`
	TitleGroupId   int32     `json:"title_group_id"`
	TitleGroupName string    `json:"title_group_name"`
}
