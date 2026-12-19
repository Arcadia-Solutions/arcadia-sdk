package arcadia

import "time"

type TitleGroupTag struct {
	CreatedAt   time.Time `json:"created_at"`
	CreatedById int32     `json:"created_by_id"`
	Id          int32     `json:"id"`
	Name        string    `json:"name"`
	Synonyms    []string  `json:"synonyms"`
}
