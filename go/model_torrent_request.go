package arcadia

import "time"

type TorrentRequest struct {
	// only set for books
	BookFormat        *BookFormat         `json:"book_format,omitempty"`
	Container         []string            `json:"container"`
	CreatedAt         time.Time           `json:"created_at"`
	CreatedById       int32               `json:"created_by_id"`
	Description       *string             `json:"description,omitempty"`
	EditionName       *string             `json:"edition_name,omitempty"`
	Features          []Features          `json:"features"`
	FilledAt          *time.Time          `json:"filled_at,omitempty"`
	FilledByTorrentId *int32              `json:"filled_by_torrent_id,omitempty"`
	FilledByUserId    *int32              `json:"filled_by_user_id,omitempty"`
	Id                int64               `json:"id"`
	Media             TorrentRequestMedia `json:"media"`
	ReleaseGroup      *string             `json:"release_group,omitempty"`
	Source            []Source            `json:"source"`
	TitleGroupId      int32               `json:"title_group_id"`
	UpdatedAt         time.Time           `json:"updated_at"`
}
