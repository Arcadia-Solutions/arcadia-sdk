package arcadia

type UserCreatedConversationMessage struct {
	Content        string `json:"content"`
	ConversationId int64  `json:"conversation_id"`
}
