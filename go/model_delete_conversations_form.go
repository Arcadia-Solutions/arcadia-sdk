package arcadia

type DeleteConversationsForm struct {
	ConversationIds []int64 `json:"conversation_ids"`
}
