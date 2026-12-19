package arcadia

type WikiSearchOrderByColumn string

const (
	WikiSearchOrderByColumnTitle     WikiSearchOrderByColumn = "title"
	WikiSearchOrderByColumnCreatedAt WikiSearchOrderByColumn = "created_at"
	WikiSearchOrderByColumnUpdatedAt WikiSearchOrderByColumn = "updated_at"
)
