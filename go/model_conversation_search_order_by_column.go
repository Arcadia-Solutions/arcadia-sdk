package arcadia

type ConversationSearchOrderByColumn string

const (
	ConversationSearchOrderByColumnCreatedAt      ConversationSearchOrderByColumn = "created_at"
	ConversationSearchOrderByColumnLastMessage    ConversationSearchOrderByColumn = "last_message"
	ConversationSearchOrderByColumnMessagesAmount ConversationSearchOrderByColumn = "messages_amount"
	ConversationSearchOrderByColumnSubject        ConversationSearchOrderByColumn = "subject"
)
