package arcadia

type MergeTitleGroupsQuery struct {
	SourceTitleGroupId int32 `json:"source_title_group_id"`
	TargetTitleGroupId int32 `json:"target_title_group_id"`
}
