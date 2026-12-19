package arcadia

type CollageSearchOrderByColumn string

const (
	CollageSearchOrderByColumnCategory      CollageSearchOrderByColumn = "category"
	CollageSearchOrderByColumnName          CollageSearchOrderByColumn = "name"
	CollageSearchOrderByColumnEntriesAmount CollageSearchOrderByColumn = "entries_amount"
	CollageSearchOrderByColumnCreatedBy     CollageSearchOrderByColumn = "created_by"
	CollageSearchOrderByColumnCreatedAt     CollageSearchOrderByColumn = "created_at"
	CollageSearchOrderByColumnLastEntryAt   CollageSearchOrderByColumn = "last_entry_at"
)
