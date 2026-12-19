package arcadia

import "time"

type ConversationMessage struct {
	Content        string    `json:"content"`
	ConversationId int64     `json:"conversation_id"`
	CreatedAt      time.Time `json:"created_at"`
	CreatedById    int32     `json:"created_by_id"`
	Id             int64     `json:"id"`
}
