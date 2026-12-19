package arcadia

type ArtistSearchOrderByColumn string

const (
	ArtistSearchOrderByColumnName              ArtistSearchOrderByColumn = "name"
	ArtistSearchOrderByColumnCreatedAt         ArtistSearchOrderByColumn = "created_at"
	ArtistSearchOrderByColumnTitleGroupsAmount ArtistSearchOrderByColumn = "title_groups_amount"
)
