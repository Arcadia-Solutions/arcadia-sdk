package arcadia

import "time"

type ConversationMessageHierarchy struct {
	Content   string         `json:"content"`
	CreatedAt time.Time      `json:"created_at"`
	CreatedBy UserLiteAvatar `json:"created_by"`
	Id        int64          `json:"id"`
}
