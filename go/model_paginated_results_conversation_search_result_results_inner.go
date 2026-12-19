package arcadia

import "time"

type PaginatedResultsConversationSearchResultResultsInner struct {
	ConversationCreatedAt        time.Time  `json:"conversation_created_at"`
	ConversationId               int64      `json:"conversation_id"`
	CorrespondentBanned          bool       `json:"correspondent_banned"`
	CorrespondentId              int32      `json:"correspondent_id"`
	CorrespondentUsername        string     `json:"correspondent_username"`
	CorrespondentWarned          bool       `json:"correspondent_warned"`
	LastMessageCreatedAt         time.Time  `json:"last_message_created_at"`
	LastMessageCreatedById       int32      `json:"last_message_created_by_id"`
	LastMessageCreatedByUsername string     `json:"last_message_created_by_username"`
	Locked                       bool       `json:"locked"`
	MessagesAmount               int64      `json:"messages_amount"`
	ReceiverBanned               bool       `json:"receiver_banned"`
	ReceiverId                   int32      `json:"receiver_id"`
	ReceiverLastSeenAt           *time.Time `json:"receiver_last_seen_at,omitempty"`
	ReceiverUsername             string     `json:"receiver_username"`
	ReceiverWarned               bool       `json:"receiver_warned"`
	SenderBanned                 bool       `json:"sender_banned"`
	SenderId                     int32      `json:"sender_id"`
	SenderLastSeenAt             time.Time  `json:"sender_last_seen_at"`
	SenderUsername               string     `json:"sender_username"`
	SenderWarned                 bool       `json:"sender_warned"`
	Subject                      string     `json:"subject"`
}
