package arcadia

type UserCreatedConversation struct {
	FirstMessage UserCreatedConversationMessage `json:"first_message"`
	ReceiverId   int32                          `json:"receiver_id"`
	Subject      string                         `json:"subject"`
}
