package arcadia

type UserCreatedCollageEntry struct {
	CollageId    int64   `json:"collage_id"`
	Note         *string `json:"note,omitempty"`
	TitleGroupId int32   `json:"title_group_id"`
}
