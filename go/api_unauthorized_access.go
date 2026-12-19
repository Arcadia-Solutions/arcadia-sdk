package arcadia

import (
	"context"
	"net/http"
)

// SearchUnauthorizedAccessLogsParams holds the query parameters of SearchUnauthorizedAccessLogs
type SearchUnauthorizedAccessLogsParams struct {
	UserId          *int32
	FromDate        string
	ToDate          string
	Permission      *UserPermission
	SortByColumn    UnauthorizedAccessSortByColumn
	SortByDirection OrderByDirection
	Page            int64
	PageSize        int64
}

// SearchUnauthorizedAccessLogs sends GET /api/unauthorized-access
func (c *Client) SearchUnauthorizedAccessLogs(ctx context.Context, params SearchUnauthorizedAccessLogsParams) (*SearchUnauthorizedAccessLogs200Response, error) {
	return sendJSON[*SearchUnauthorizedAccessLogs200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/unauthorized-access",
		query: []param{
			{"user_id", params.UserId},
			{"from_date", params.FromDate},
			{"to_date", params.ToDate},
			{"permission", params.Permission},
			{"sort_by_column", params.SortByColumn},
			{"sort_by_direction", params.SortByDirection},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}
