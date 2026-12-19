package arcadia

type EditedWikiArticle struct {
	Body  string `json:"body"`
	Id    int64  `json:"id"`
	Title string `json:"title"`
}
