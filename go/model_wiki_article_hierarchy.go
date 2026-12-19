package arcadia

import "time"

type WikiArticleHierarchy struct {
	Body                string               `json:"body"`
	CreatedAt           time.Time            `json:"created_at"`
	CreatedBy           UserLite             `json:"created_by"`
	Id                  int64                `json:"id"`
	SimilarWikiArticles []SimilarWikiArticle `json:"similar_wiki_articles"`
	Title               string               `json:"title"`
	UpdatedAt           time.Time            `json:"updated_at"`
	UpdatedBy           UserLite             `json:"updated_by"`
}
