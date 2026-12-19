package arcadia

import "time"

type CssSheet struct {
	CreatedAt       time.Time `json:"created_at"`
	CreatedById     int32     `json:"created_by_id"`
	Css             string    `json:"css"`
	Name            string    `json:"name"`
	PreviewImageUrl string    `json:"preview_image_url"`
}
