package arcadia

type UserCreatedGift struct {
	BonusPoints     int64  `json:"bonus_points"`
	FreeleechTokens int32  `json:"freeleech_tokens"`
	Message         string `json:"message"`
	ReceiverId      int32  `json:"receiver_id"`
}
