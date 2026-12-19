package arcadia

import "time"

type PaginatedResultsUserEditChangeLogResultResultsInner struct {
	EditedAt time.Time            `json:"edited_at"`
	EditedBy UserLiteAvatar       `json:"edited_by"`
	Edits    map[string]FieldEdit `json:"edits"`
	Id       int64                `json:"id"`
	ItemId   int64                `json:"item_id"`
	ItemType string               `json:"item_type"`
}
