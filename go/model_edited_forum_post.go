package arcadia

type EditedForumPost struct {
	Content string `json:"content"`
	Id      int64  `json:"id"`
	Locked  bool   `json:"locked"`
	Sticky  bool   `json:"sticky"`
}
