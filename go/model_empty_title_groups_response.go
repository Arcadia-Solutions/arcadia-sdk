package arcadia

type EmptyTitleGroupsResponse struct {
	Amount      int64                     `json:"amount"`
	TitleGroups []TitleGroupHierarchyLite `json:"title_groups"`
}
