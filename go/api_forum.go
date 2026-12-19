package arcadia

import (
	"context"
	"net/http"
)

// AddForumSubCategoryAllowedPoster sends POST /api/forum/sub-category/allowed-poster
func (c *Client) AddForumSubCategoryAllowedPoster(ctx context.Context, forumSubCategoryAllowedPoster ForumSubCategoryAllowedPoster) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/forum/sub-category/allowed-poster",
		body:   forumSubCategoryAllowedPoster,
	})
}

// CreateForumCategory sends POST /api/forum/category
func (c *Client) CreateForumCategory(ctx context.Context, userCreatedForumCategory UserCreatedForumCategory) (*EditForumCategory200Response, error) {
	return sendJSON[*EditForumCategory200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/forum/category",
		body:   userCreatedForumCategory,
	})
}

// CreateForumPoll sends POST /api/forum/poll
func (c *Client) CreateForumPoll(ctx context.Context, userCreatedForumPoll UserCreatedForumPoll) (*CreateForumPoll201Response, error) {
	return sendJSON[*CreateForumPoll201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/forum/poll",
		body:   userCreatedForumPoll,
	})
}

// CreateForumPollVote sends POST /api/forum/poll/vote
func (c *Client) CreateForumPollVote(ctx context.Context, userCreatedForumPollVote UserCreatedForumPollVote) (*CreateForumPollVote201Response, error) {
	return sendJSON[*CreateForumPollVote201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/forum/poll/vote",
		body:   userCreatedForumPollVote,
	})
}

// CreateForumPost sends POST /api/forum/post
func (c *Client) CreateForumPost(ctx context.Context, userCreatedForumPost UserCreatedForumPost) (*EditForumPost200Response, error) {
	return sendJSON[*EditForumPost200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/forum/post",
		body:   userCreatedForumPost,
	})
}

// CreateForumPostReaction sends POST /api/forum/post/reaction
func (c *Client) CreateForumPostReaction(ctx context.Context, userCreatedForumPostReaction UserCreatedForumPostReaction) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/forum/post/reaction",
		body:   userCreatedForumPostReaction,
	})
}

// CreateForumSubCategory sends POST /api/forum/sub-category
func (c *Client) CreateForumSubCategory(ctx context.Context, userCreatedForumSubCategory UserCreatedForumSubCategory) (*EditForumSubCategory200Response, error) {
	return sendJSON[*EditForumSubCategory200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/forum/sub-category",
		body:   userCreatedForumSubCategory,
	})
}

// CreateForumThread sends POST /api/forum/thread
func (c *Client) CreateForumThread(ctx context.Context, userCreatedForumThread UserCreatedForumThread) (*CreateForumThread200Response, error) {
	return sendJSON[*CreateForumThread200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/forum/thread",
		body:   userCreatedForumThread,
	})
}

// DeleteForumCategoryParams holds the query parameters of DeleteForumCategory
type DeleteForumCategoryParams struct {
	Id int32 // Forum category ID to delete
}

// DeleteForumCategory sends DELETE /api/forum/category
func (c *Client) DeleteForumCategory(ctx context.Context, params DeleteForumCategoryParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/forum/category",
		query: []param{
			{"id", params.Id},
		},
	})
}

// DeleteForumPostParams holds the query parameters of DeleteForumPost
type DeleteForumPostParams struct {
	Id int64 // Forum post ID to delete
}

// DeleteForumPost sends DELETE /api/forum/post
func (c *Client) DeleteForumPost(ctx context.Context, params DeleteForumPostParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/forum/post",
		query: []param{
			{"id", params.Id},
		},
	})
}

// DeleteForumPostReactionParams holds the query parameters of DeleteForumPostReaction
type DeleteForumPostReactionParams struct {
	ForumPostId int64 // Forum post ID to unreact from
	EmojiId     int32 // Emoji ID to remove the reaction of
}

// DeleteForumPostReaction sends DELETE /api/forum/post/reaction
func (c *Client) DeleteForumPostReaction(ctx context.Context, params DeleteForumPostReactionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/forum/post/reaction",
		query: []param{
			{"forum_post_id", params.ForumPostId},
			{"emoji_id", params.EmojiId},
		},
	})
}

// DeleteForumSubCategoryParams holds the query parameters of DeleteForumSubCategory
type DeleteForumSubCategoryParams struct {
	Id int32 // Forum sub-category ID to delete
}

// DeleteForumSubCategory sends DELETE /api/forum/sub-category
func (c *Client) DeleteForumSubCategory(ctx context.Context, params DeleteForumSubCategoryParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/forum/sub-category",
		query: []param{
			{"id", params.Id},
		},
	})
}

// DeleteForumThreadParams holds the query parameters of DeleteForumThread
type DeleteForumThreadParams struct {
	Id int64 // Forum thread ID to delete
}

// DeleteForumThread sends DELETE /api/forum/thread
func (c *Client) DeleteForumThread(ctx context.Context, params DeleteForumThreadParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/forum/thread",
		query: []param{
			{"id", params.Id},
		},
	})
}

// EditForumCategory sends PUT /api/forum/category
func (c *Client) EditForumCategory(ctx context.Context, editedForumCategory EditedForumCategory) (*EditForumCategory200Response, error) {
	return sendJSON[*EditForumCategory200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/forum/category",
		body:   editedForumCategory,
	})
}

// EditForumPost sends PUT /api/forum/post
func (c *Client) EditForumPost(ctx context.Context, editedForumPost EditedForumPost) (*EditForumPost200Response, error) {
	return sendJSON[*EditForumPost200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/forum/post",
		body:   editedForumPost,
	})
}

// EditForumSubCategory sends PUT /api/forum/sub-category
func (c *Client) EditForumSubCategory(ctx context.Context, editedForumSubCategory EditedForumSubCategory) (*EditForumSubCategory200Response, error) {
	return sendJSON[*EditForumSubCategory200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/forum/sub-category",
		body:   editedForumSubCategory,
	})
}

// EditForumThread sends PUT /api/forum/thread
func (c *Client) EditForumThread(ctx context.Context, editedForumThread EditedForumThread) (*EditForumThread200Response, error) {
	return sendJSON[*EditForumThread200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/forum/thread",
		body:   editedForumThread,
	})
}

// GetForum sends GET /api/forum
func (c *Client) GetForum(ctx context.Context) (*GetForum200Response, error) {
	return sendJSON[*GetForum200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/forum",
	})
}

// GetForumCategoryParams holds the query parameters of GetForumCategory
type GetForumCategoryParams struct {
	Id int32
}

// GetForumCategory sends GET /api/forum/category
func (c *Client) GetForumCategory(ctx context.Context, params GetForumCategoryParams) (*GetForumCategory200Response, error) {
	return sendJSON[*GetForumCategory200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/forum/category",
		query: []param{
			{"id", params.Id},
		},
	})
}

// GetForumPostReactionUsersParams holds the query parameters of GetForumPostReactionUsers
type GetForumPostReactionUsersParams struct {
	ForumPostId int64
}

// GetForumPostReactionUsers sends GET /api/forum/post/reaction/users
func (c *Client) GetForumPostReactionUsers(ctx context.Context, params GetForumPostReactionUsersParams) (*GetForumPostReactionUsers200Response, error) {
	return sendJSON[*GetForumPostReactionUsers200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/forum/post/reaction/users",
		query: []param{
			{"forum_post_id", params.ForumPostId},
		},
	})
}

// GetForumSubCategoryAllowedPostersParams holds the query parameters of GetForumSubCategoryAllowedPosters
type GetForumSubCategoryAllowedPostersParams struct {
	ForumSubCategoryId int32 // Forum sub-category ID
}

// GetForumSubCategoryAllowedPosters sends GET /api/forum/sub-category/allowed-poster
func (c *Client) GetForumSubCategoryAllowedPosters(ctx context.Context, params GetForumSubCategoryAllowedPostersParams) (*GetForumSubCategoryAllowedPosters200Response, error) {
	return sendJSON[*GetForumSubCategoryAllowedPosters200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/forum/sub-category/allowed-poster",
		query: []param{
			{"forum_sub_category_id", params.ForumSubCategoryId},
		},
	})
}

// GetForumSubCategoryThreadsParams holds the query parameters of GetForumSubCategoryThreads
type GetForumSubCategoryThreadsParams struct {
	Id               int32
	Page             int32
	PageSize         int32
	OrderByColumn    *ForumSubCategoryThreadsOrderByColumn // without it, the threads keep the sub-category's `thread_sort_by` and `thread_sort_direction`
	OrderByDirection *OrderByDirection                     // ignored without `order_by_column`
}

// GetForumSubCategoryThreads sends GET /api/forum/sub-category
func (c *Client) GetForumSubCategoryThreads(ctx context.Context, params GetForumSubCategoryThreadsParams) (*GetForumSubCategoryThreads200Response, error) {
	return sendJSON[*GetForumSubCategoryThreads200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/forum/sub-category",
		query: []param{
			{"id", params.Id},
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}

// GetForumThreadParams holds the query parameters of GetForumThread
type GetForumThreadParams struct {
	Id int64
}

// GetForumThread sends GET /api/forum/thread
func (c *Client) GetForumThread(ctx context.Context, params GetForumThreadParams) (*GetForumThread200Response, error) {
	return sendJSON[*GetForumThread200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/forum/thread",
		query: []param{
			{"id", params.Id},
		},
	})
}

// GetForumThreadPostsParams holds the query parameters of GetForumThreadPosts
type GetForumThreadPostsParams struct {
	ThreadId int64
	Page     *int32
	PageSize int32
	PostId   *int64
}

// GetForumThreadPosts sends GET /api/forum/thread/posts
func (c *Client) GetForumThreadPosts(ctx context.Context, params GetForumThreadPostsParams) (*GetForumThreadPosts200Response, error) {
	return sendJSON[*GetForumThreadPosts200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/forum/thread/posts",
		query: []param{
			{"thread_id", params.ThreadId},
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"post_id", params.PostId},
		},
	})
}

// PinForumThread sends PUT /api/forum/thread/pin
func (c *Client) PinForumThread(ctx context.Context, pinForumThread PinForumThread) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPut,
		path:   "/api/forum/thread/pin",
		body:   pinForumThread,
	})
}

// RemoveForumSubCategoryAllowedPoster sends DELETE /api/forum/sub-category/allowed-poster
func (c *Client) RemoveForumSubCategoryAllowedPoster(ctx context.Context, forumSubCategoryAllowedPoster ForumSubCategoryAllowedPoster) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/forum/sub-category/allowed-poster",
		body:   forumSubCategoryAllowedPoster,
	})
}

// ReorderForumCategories sends PUT /api/forum/category/reorder
func (c *Client) ReorderForumCategories(ctx context.Context, reorderForumCategories ReorderForumCategories) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPut,
		path:   "/api/forum/category/reorder",
		body:   reorderForumCategories,
	})
}

// ReorderForumSubCategories sends PUT /api/forum/sub-category/reorder
func (c *Client) ReorderForumSubCategories(ctx context.Context, reorderForumSubCategories ReorderForumSubCategories) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPut,
		path:   "/api/forum/sub-category/reorder",
		body:   reorderForumSubCategories,
	})
}
