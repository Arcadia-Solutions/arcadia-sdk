package arcadia

type DeleteCollageEntriesQuery struct {
	CollageId    int64 `json:"collage_id"`
	TitleGroupId int32 `json:"title_group_id"`
}
