package arcadia

type MergeTitleGroupTagsRequest struct {
	// the tag that is merged away: its title groups and its names go to the target tag, and it ends up soft deleted
	SourceTagId int32 `json:"source_tag_id"`
	TargetTagId int32 `json:"target_tag_id"`
}
