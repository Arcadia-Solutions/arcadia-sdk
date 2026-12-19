package arcadia

import "time"

type Conversation struct {
	CreatedAt          time.Time `json:"created_at"`
	Id                 int64     `json:"id"`
	Locked             bool      `json:"locked"`
	ReceiverId         int32     `json:"receiver_id"`
	ReceiverLastSeenAt time.Time `json:"receiver_last_seen_at"`
	SenderId           int32     `json:"sender_id"`
	SenderLastSeenAt   time.Time `json:"sender_last_seen_at"`
	Subject            string    `json:"subject"`
}
