package arcadia

import "time"

type ConversationHierarchy struct {
	CreatedAt          time.Time                      `json:"created_at"`
	Id                 int64                          `json:"id"`
	Locked             bool                           `json:"locked"`
	Messages           []ConversationMessageHierarchy `json:"messages"`
	Receiver           UserLiteAvatar                 `json:"receiver"`
	ReceiverLastSeenAt time.Time                      `json:"receiver_last_seen_at"`
	Sender             UserLiteAvatar                 `json:"sender"`
	SenderLastSeenAt   time.Time                      `json:"sender_last_seen_at"`
	Subject            string                         `json:"subject"`
}
