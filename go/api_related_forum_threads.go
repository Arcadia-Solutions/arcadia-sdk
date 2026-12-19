package arcadia

import (
	"context"
	"net/http"
)

// CreateRelatedForumThread sends POST /api/related-forum-threads
func (c *Client) CreateRelatedForumThread(ctx context.Context, createRelatedForumThread CreateRelatedForumThread) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/related-forum-threads",
		body:   createRelatedForumThread,
	})
}

// DeleteRelatedForumThreadParams holds the query parameters of DeleteRelatedForumThread
type DeleteRelatedForumThreadParams struct {
	ItemType      SiteHighlightItemType
	ItemId        int64
	ForumThreadId int64
}

// DeleteRelatedForumThread sends DELETE /api/related-forum-threads
func (c *Client) DeleteRelatedForumThread(ctx context.Context, params DeleteRelatedForumThreadParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/related-forum-threads",
		query: []param{
			{"item_type", params.ItemType},
			{"item_id", params.ItemId},
			{"forum_thread_id", params.ForumThreadId},
		},
	})
}
