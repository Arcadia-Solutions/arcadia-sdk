package arcadia

type UnauthorizedAccessSortByColumn string

const (
	UnauthorizedAccessSortByColumnCreatedAt         UnauthorizedAccessSortByColumn = "created_at"
	UnauthorizedAccessSortByColumnMissingPermission UnauthorizedAccessSortByColumn = "missing_permission"
	UnauthorizedAccessSortByColumnUsername          UnauthorizedAccessSortByColumn = "username"
	UnauthorizedAccessSortByColumnPath              UnauthorizedAccessSortByColumn = "path"
)
