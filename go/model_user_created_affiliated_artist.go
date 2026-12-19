package arcadia

type UserCreatedAffiliatedArtist struct {
	ArtistId     int64        `json:"artist_id"`
	Nickname     *string      `json:"nickname,omitempty"`
	Roles        []ArtistRole `json:"roles"`
	TitleGroupId int32        `json:"title_group_id"`
}
