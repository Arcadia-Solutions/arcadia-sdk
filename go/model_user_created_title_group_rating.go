package arcadia

type UserCreatedTitleGroupRating struct {
	Comment      *string `json:"comment,omitempty"`
	Rating       int32   `json:"rating"`
	TitleGroupId int32   `json:"title_group_id"`
}
