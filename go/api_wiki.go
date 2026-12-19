package arcadia

import (
	"context"
	"net/http"
)

// CreateWikiArticle sends POST /api/wiki/articles
func (c *Client) CreateWikiArticle(ctx context.Context, userCreatedWikiArticle UserCreatedWikiArticle) (*EditWikiArticle200Response, error) {
	return sendJSON[*EditWikiArticle200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/wiki/articles",
		body:   userCreatedWikiArticle,
	})
}

// EditWikiArticle sends PUT /api/wiki/articles
func (c *Client) EditWikiArticle(ctx context.Context, editedWikiArticle EditedWikiArticle) (*EditWikiArticle200Response, error) {
	return sendJSON[*EditWikiArticle200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/wiki/articles",
		body:   editedWikiArticle,
	})
}

// GetWikiArticleParams holds the query parameters of GetWikiArticle
type GetWikiArticleParams struct {
	Id int64
}

// GetWikiArticle sends GET /api/wiki/articles
func (c *Client) GetWikiArticle(ctx context.Context, params GetWikiArticleParams) (*GetWikiArticle200Response, error) {
	return sendJSON[*GetWikiArticle200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/wiki/articles",
		query: []param{
			{"id", params.Id},
		},
	})
}

// LinkSimilarWikiArticles sends POST /api/wiki/articles/similar
func (c *Client) LinkSimilarWikiArticles(ctx context.Context, similarWikiArticlesLink SimilarWikiArticlesLink) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/wiki/articles/similar",
		body:   similarWikiArticlesLink,
	})
}

// UnlinkSimilarWikiArticles sends DELETE /api/wiki/articles/similar
func (c *Client) UnlinkSimilarWikiArticles(ctx context.Context, similarWikiArticlesLink SimilarWikiArticlesLink) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/wiki/articles/similar",
		body:   similarWikiArticlesLink,
	})
}
