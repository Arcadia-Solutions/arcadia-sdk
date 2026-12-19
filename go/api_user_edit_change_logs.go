package arcadia

import (
	"context"
	"net/http"
)

// DeleteAllUserEditChangeLogs sends DELETE /api/user-edit-change-logs/all
func (c *Client) DeleteAllUserEditChangeLogs(ctx context.Context) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/user-edit-change-logs/all",
	})
}

// DeleteUserEditChangeLogParams holds the query parameters of DeleteUserEditChangeLog
type DeleteUserEditChangeLogParams struct {
	Id int64
}

// DeleteUserEditChangeLog sends DELETE /api/user-edit-change-logs
func (c *Client) DeleteUserEditChangeLog(ctx context.Context, params DeleteUserEditChangeLogParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/user-edit-change-logs",
		query: []param{
			{"id", params.Id},
		},
	})
}

// SearchUserEditChangeLogsParams holds the query parameters of SearchUserEditChangeLogs
type SearchUserEditChangeLogsParams struct {
	UserId          *int32
	ItemType        *string
	SortByColumn    UserEditChangeLogSortByColumn
	SortByDirection OrderByDirection
	Page            int64
	PageSize        int64
}

// SearchUserEditChangeLogs sends GET /api/user-edit-change-logs
func (c *Client) SearchUserEditChangeLogs(ctx context.Context, params SearchUserEditChangeLogsParams) (*SearchUserEditChangeLogs200Response, error) {
	return sendJSON[*SearchUserEditChangeLogs200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/user-edit-change-logs",
		query: []param{
			{"user_id", params.UserId},
			{"item_type", params.ItemType},
			{"sort_by_column", params.SortByColumn},
			{"sort_by_direction", params.SortByDirection},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}
