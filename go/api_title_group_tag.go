package arcadia

import (
	"context"
	"net/http"
	"time"
)

// ApplyTagToTitleGroup sends POST /api/title-group-tags/apply
func (c *Client) ApplyTagToTitleGroup(ctx context.Context, appliedTitleGroupTag AppliedTitleGroupTag) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/title-group-tags/apply",
		body:   appliedTitleGroupTag,
	})
}

// CreateTitleGroupTag sends POST /api/title-group-tags
func (c *Client) CreateTitleGroupTag(ctx context.Context, userCreatedTitleGroupTag UserCreatedTitleGroupTag) (*EditTitleGroupTag200Response, error) {
	return sendJSON[*EditTitleGroupTag200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/title-group-tags",
		body:   userCreatedTitleGroupTag,
	})
}

// DeleteTitleGroupTag sends DELETE /api/title-group-tags
func (c *Client) DeleteTitleGroupTag(ctx context.Context, deleteTitleGroupTagRequest DeleteTitleGroupTagRequest) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/title-group-tags",
		body:   deleteTitleGroupTagRequest,
	})
}

// EditTitleGroupTag sends PUT /api/title-group-tags
func (c *Client) EditTitleGroupTag(ctx context.Context, editedTitleGroupTag EditedTitleGroupTag) (*EditTitleGroupTag200Response, error) {
	return sendJSON[*EditTitleGroupTag200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/title-group-tags",
		body:   editedTitleGroupTag,
	})
}

// MergeTitleGroupTags sends POST /api/title-group-tags/merge
func (c *Client) MergeTitleGroupTags(ctx context.Context, mergeTitleGroupTagsRequest MergeTitleGroupTagsRequest) (*EditTitleGroupTag200Response, error) {
	return sendJSON[*EditTitleGroupTag200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/title-group-tags/merge",
		body:   mergeTitleGroupTagsRequest,
	})
}

// RemoveTagFromTitleGroup sends DELETE /api/title-group-tags/remove
func (c *Client) RemoveTagFromTitleGroup(ctx context.Context, removedTitleGroupTag RemovedTitleGroupTag) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/title-group-tags/remove",
		body:   removedTitleGroupTag,
	})
}

// RestoreTitleGroupTag sends PUT /api/title-group-tags/restore
func (c *Client) RestoreTitleGroupTag(ctx context.Context, restoreTitleGroupTagRequest RestoreTitleGroupTagRequest) (*EditTitleGroupTag200Response, error) {
	return sendJSON[*EditTitleGroupTag200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/title-group-tags/restore",
		body:   restoreTitleGroupTagRequest,
	})
}

// SearchTitleGroupAppliedTagsParams holds the query parameters of SearchTitleGroupAppliedTags
type SearchTitleGroupAppliedTagsParams struct {
	TagName                  *string // exact name of the tag
	Username                 *string // partial username of the user who applied the tag
	TitleGroupName           *string // partial name of the title group
	ContentType              *ContentType
	UserAppliedTagsAfter     *time.Time // start of the time range used to compute `user_applied_tags_amount`, does not filter the results
	UserAppliedTagsBefore    *time.Time // end of the time range used to compute `user_applied_tags_amount`, does not filter the results
	ExcludeTitleGroupCreator bool       // when true, only the tags applied by a user who did not create the title group are returned
	Page                     int32
	PageSize                 int32
	OrderByColumn            TitleGroupAppliedTagOrderByColumn
	OrderByDirection         OrderByDirection
}

// SearchTitleGroupAppliedTags sends GET /api/title-group-tags/applied
func (c *Client) SearchTitleGroupAppliedTags(ctx context.Context, params SearchTitleGroupAppliedTagsParams) (*SearchTitleGroupAppliedTags200Response, error) {
	return sendJSON[*SearchTitleGroupAppliedTags200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/title-group-tags/applied",
		query: []param{
			{"tag_name", params.TagName},
			{"username", params.Username},
			{"title_group_name", params.TitleGroupName},
			{"content_type", params.ContentType},
			{"user_applied_tags_after", params.UserAppliedTagsAfter},
			{"user_applied_tags_before", params.UserAppliedTagsBefore},
			{"exclude_title_group_creator", params.ExcludeTitleGroupCreator},
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}
