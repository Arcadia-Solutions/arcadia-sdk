package arcadia

type UserEditChangeLogSortByColumn string

const (
	UserEditChangeLogSortByColumnEditedAt UserEditChangeLogSortByColumn = "edited_at"
	UserEditChangeLogSortByColumnEditedBy UserEditChangeLogSortByColumn = "edited_by"
	UserEditChangeLogSortByColumnItemType UserEditChangeLogSortByColumn = "item_type"
)
