package arcadia

import "time"

type TitleGroupComment struct {
	AnswersToCommentId *int64    `json:"answers_to_comment_id,omitempty"`
	Content            string    `json:"content"`
	CreatedAt          time.Time `json:"created_at"`
	CreatedById        int32     `json:"created_by_id"`
	Id                 int64     `json:"id"`
	Locked             bool      `json:"locked"`
	RefersToTorrentId  *int32    `json:"refers_to_torrent_id,omitempty"`
	TitleGroupId       int32     `json:"title_group_id"`
	UpdatedAt          time.Time `json:"updated_at"`
}
