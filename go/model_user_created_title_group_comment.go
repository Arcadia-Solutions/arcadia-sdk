package arcadia

type UserCreatedTitleGroupComment struct {
	AnswersToCommentId *int64 `json:"answers_to_comment_id,omitempty"`
	Content            string `json:"content"`
	RefersToTorrentId  *int32 `json:"refers_to_torrent_id,omitempty"`
	TitleGroupId       int32  `json:"title_group_id"`
}
