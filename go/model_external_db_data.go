package arcadia

type ExternalDBData struct {
	AffiliatedArtists    []AffiliatedArtistHierarchy `json:"affiliated_artists"`
	EditionGroup         *UserCreatedEditionGroup    `json:"edition_group,omitempty"`
	ExistingTitleGroupId *int32                      `json:"existing_title_group_id,omitempty"`
	TitleGroup           *UserCreatedTitleGroup      `json:"title_group,omitempty"`
}
