package arcadia

// ForumThreadSortDirection The direction `thread_sort_by` is applied in. Defaults to `Descending` and is changeable by users with the edit forum sub-category permission.
type ForumThreadSortDirection string

const (
	ForumThreadSortDirectionAscending  ForumThreadSortDirection = "ascending"
	ForumThreadSortDirectionDescending ForumThreadSortDirection = "descending"
)
