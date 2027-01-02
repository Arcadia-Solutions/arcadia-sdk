package arcadia

type ExternalDBData struct {
	AffiliatedArtists []AffiliatedArtistHierarchy `json:"affiliated_artists"`
	EditionGroup      *UserCreatedEditionGroup    `json:"edition_group,omitempty"`
	// The title group already having the link. When `title_group` is given as well, the link is one shared by its master group, so the title can still be uploaded for another platform.
	ExistingTitleGroupId *int32                 `json:"existing_title_group_id,omitempty"`
	TitleGroup           *UserCreatedTitleGroup `json:"title_group,omitempty"`
}
