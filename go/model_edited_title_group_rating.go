package arcadia

type EditedTitleGroupRating struct {
	Comment *string `json:"comment,omitempty"`
	Rating  int32   `json:"rating"`
}
