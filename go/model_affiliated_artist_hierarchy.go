package arcadia

import "time"

type AffiliatedArtistHierarchy struct {
	Artist       Artist       `json:"artist"`
	ArtistId     int64        `json:"artist_id"`
	CreatedAt    time.Time    `json:"created_at"`
	CreatedById  int32        `json:"created_by_id"`
	Id           int64        `json:"id"`
	Nickname     *string      `json:"nickname,omitempty"`
	Roles        []ArtistRole `json:"roles"`
	TitleGroupId int32        `json:"title_group_id"`
}
