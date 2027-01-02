package arcadia

import (
	"context"
	"net/http"
)

// AwardUserBadge sends POST /api/user-badges/award
func (c *Client) AwardUserBadge(ctx context.Context, userBadgeManualAward UserBadgeManualAward) (*AwardUserBadge201Response, error) {
	return sendJSON[*AwardUserBadge201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/user-badges/award",
		body:   userBadgeManualAward,
	})
}

// CreateUserBadge sends POST /api/user-badges
func (c *Client) CreateUserBadge(ctx context.Context, userCreatedUserBadge UserCreatedUserBadge) (*EditUserBadge200Response, error) {
	return sendJSON[*EditUserBadge200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/user-badges",
		body:   userCreatedUserBadge,
	})
}

// DeleteUserBadge sends DELETE /api/user-badges/{id}
func (c *Client) DeleteUserBadge(ctx context.Context, id int32) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/user-badges/{id}",
		pathParams: []param{{"id", id}},
	})
}

// EditUserBadge sends PUT /api/user-badges
func (c *Client) EditUserBadge(ctx context.Context, editedUserBadge EditedUserBadge) (*EditUserBadge200Response, error) {
	return sendJSON[*EditUserBadge200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/user-badges",
		body:   editedUserBadge,
	})
}

// ListUserBadges The secret badges are hidden from the viewers lacking the `view_invisible_user_badges` permission
func (c *Client) ListUserBadges(ctx context.Context) (*ListUserBadges200Response, error) {
	return sendJSON[*ListUserBadges200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/user-badges",
	})
}

// ListUserEarnedBadgesParams holds the query parameters of ListUserEarnedBadges
type ListUserEarnedBadgesParams struct {
	UserId int32
}

// ListUserEarnedBadges The user and every badge they earned, most recently earned first
func (c *Client) ListUserEarnedBadges(ctx context.Context, params ListUserEarnedBadgesParams) (*ListUserEarnedBadges200Response, error) {
	return sendJSON[*ListUserEarnedBadges200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/user-badges/earned",
		query: []param{
			{"user_id", params.UserId},
		},
	})
}

// ReorderUserBadges sends PUT /api/user-badges/reorder
func (c *Client) ReorderUserBadges(ctx context.Context, reorderUserBadges ReorderUserBadges) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPut,
		path:   "/api/user-badges/reorder",
		body:   reorderUserBadges,
	})
}

// RevokeUserEarnedBadge sends DELETE /api/user-badges/award/{id}
func (c *Client) RevokeUserEarnedBadge(ctx context.Context, id int32) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/user-badges/award/{id}",
		pathParams: []param{{"id", id}},
	})
}
