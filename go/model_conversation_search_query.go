package arcadia

type ConversationSearchQuery struct {
	AllConversations bool                            `json:"all_conversations"`
	OrderByColumn    ConversationSearchOrderByColumn `json:"order_by_column"`
	OrderByDirection OrderByDirection                `json:"order_by_direction"`
	Page             int32                           `json:"page"`
	PageSize         int32                           `json:"page_size"`
	SearchTerm       *string                         `json:"search_term,omitempty"`
	SearchTitlesOnly bool                            `json:"search_titles_only"`
	UserId           *int32                          `json:"user_id,omitempty"`
}
