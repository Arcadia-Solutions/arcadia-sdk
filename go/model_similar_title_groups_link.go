package arcadia

type SimilarTitleGroupsLink struct {
	Group1 int32   `json:"group_1"`
	Group2 int32   `json:"group_2"`
	Note   *string `json:"note,omitempty"`
}
