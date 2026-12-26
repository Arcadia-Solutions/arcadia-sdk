package arcadia

type UpdateConversationsReadStatusForm struct {
	ConversationIds []int64 `json:"conversation_ids"`
	Read            bool    `json:"read"`
}
