package arcadia

import "time"

type Gift struct {
	BonusPoints     int64     `json:"bonus_points"`
	FreeleechTokens int32     `json:"freeleech_tokens"`
	Id              int64     `json:"id"`
	Message         string    `json:"message"`
	ReceiverId      int32     `json:"receiver_id"`
	SenderId        int32     `json:"sender_id"`
	SentAt          time.Time `json:"sent_at"`
}
