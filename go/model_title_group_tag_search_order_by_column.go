package arcadia

type TitleGroupTagSearchOrderByColumn string

const (
	TitleGroupTagSearchOrderByColumnCreatedAt TitleGroupTagSearchOrderByColumn = "created_at"
	TitleGroupTagSearchOrderByColumnUses      TitleGroupTagSearchOrderByColumn = "uses"
	TitleGroupTagSearchOrderByColumnName      TitleGroupTagSearchOrderByColumn = "name"
	TitleGroupTagSearchOrderByColumnCreatedBy TitleGroupTagSearchOrderByColumn = "created_by"
	TitleGroupTagSearchOrderByColumnDeletedAt TitleGroupTagSearchOrderByColumn = "deleted_at"
	TitleGroupTagSearchOrderByColumnDeletedBy TitleGroupTagSearchOrderByColumn = "deleted_by"
)
