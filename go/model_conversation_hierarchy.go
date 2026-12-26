package arcadia

import "time"

type ConversationHierarchy struct {
	CreatedAt          time.Time                      `json:"created_at"`
	Id                 int64                          `json:"id"`
	Locked             bool                           `json:"locked"`
	Messages           []ConversationMessageHierarchy `json:"messages"`
	Receiver           UserLiteAvatar                 `json:"receiver"`
	ReceiverDeletedAt  *time.Time                     `json:"receiver_deleted_at,omitempty"`
	ReceiverLastSeenAt time.Time                      `json:"receiver_last_seen_at"`
	Sender             UserLiteAvatar                 `json:"sender"`
	SenderDeletedAt    *time.Time                     `json:"sender_deleted_at,omitempty"`
	SenderLastSeenAt   time.Time                      `json:"sender_last_seen_at"`
	Subject            string                         `json:"subject"`
}
