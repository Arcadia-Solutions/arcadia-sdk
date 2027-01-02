package arcadia

type RefetchTitleGroupPublicRatingsRequest struct {
	// the links of the title group, or of its master group, to refetch the ratings of, the others are ignored
	ExternalLinks []string `json:"external_links"`
	TitleGroupId  int32    `json:"title_group_id"`
}
