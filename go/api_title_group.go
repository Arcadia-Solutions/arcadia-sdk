package arcadia

import (
	"context"
	"net/http"
)

// CreateTitleGroup sends POST /api/title-groups
func (c *Client) CreateTitleGroup(ctx context.Context, userCreatedTitleGroup UserCreatedTitleGroup) (*EditTitleGroup200Response, error) {
	return sendJSON[*EditTitleGroup200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/title-groups",
		body:   userCreatedTitleGroup,
	})
}

// CreateTitleGroupComment sends POST /api/title-groups/comments
func (c *Client) CreateTitleGroupComment(ctx context.Context, userCreatedTitleGroupComment UserCreatedTitleGroupComment) (*CreateTitleGroupComment201Response, error) {
	return sendJSON[*CreateTitleGroupComment201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/title-groups/comments",
		body:   userCreatedTitleGroupComment,
	})
}

// CreateTitleGroupRating sends POST /api/title-groups/ratings
func (c *Client) CreateTitleGroupRating(ctx context.Context, userCreatedTitleGroupRating UserCreatedTitleGroupRating) (*CreateTitleGroupRating201Response, error) {
	return sendJSON[*CreateTitleGroupRating201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/title-groups/ratings",
		body:   userCreatedTitleGroupRating,
	})
}

// DeleteTitleGroupParams holds the query parameters of DeleteTitleGroup
type DeleteTitleGroupParams struct {
	TitleGroupId int32
}

// DeleteTitleGroup sends DELETE /api/title-groups
func (c *Client) DeleteTitleGroup(ctx context.Context, params DeleteTitleGroupParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/title-groups",
		query: []param{
			{"title_group_id", params.TitleGroupId},
		},
	})
}

// DeleteTitleGroupComment sends DELETE /api/title-groups/comments/{id}
func (c *Client) DeleteTitleGroupComment(ctx context.Context, id int64) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/title-groups/comments/{id}",
		pathParams: []param{{"id", id}},
	})
}

// DeleteTitleGroupRating sends DELETE /api/title-groups/ratings/{id}
func (c *Client) DeleteTitleGroupRating(ctx context.Context, id int64) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/title-groups/ratings/{id}",
		pathParams: []param{{"id", id}},
	})
}

// EditTitleGroup sends PUT /api/title-groups
func (c *Client) EditTitleGroup(ctx context.Context, editedTitleGroup EditedTitleGroup) (*EditTitleGroup200Response, error) {
	return sendJSON[*EditTitleGroup200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/title-groups",
		body:   editedTitleGroup,
	})
}

// EditTitleGroupComment sends PUT /api/title-groups/comments/{id}
func (c *Client) EditTitleGroupComment(ctx context.Context, id int64, editedTitleGroupComment EditedTitleGroupComment) (*CreateTitleGroupComment201Response, error) {
	return sendJSON[*CreateTitleGroupComment201Response](ctx, c, request{
		method:     http.MethodPut,
		path:       "/api/title-groups/comments/{id}",
		pathParams: []param{{"id", id}},
		body:       editedTitleGroupComment,
	})
}

// EditTitleGroupRating sends PUT /api/title-groups/ratings/{id}
func (c *Client) EditTitleGroupRating(ctx context.Context, id int64, editedTitleGroupRating EditedTitleGroupRating) (*CreateTitleGroupRating201Response, error) {
	return sendJSON[*CreateTitleGroupRating201Response](ctx, c, request{
		method:     http.MethodPut,
		path:       "/api/title-groups/ratings/{id}",
		pathParams: []param{{"id", id}},
		body:       editedTitleGroupRating,
	})
}

// GetTitleGroupParams holds the query parameters of GetTitleGroup
type GetTitleGroupParams struct {
	Id int32
}

// GetTitleGroup sends GET /api/title-groups
func (c *Client) GetTitleGroup(ctx context.Context, params GetTitleGroupParams) (*GetTitleGroup200Response, error) {
	return sendJSON[*GetTitleGroup200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/title-groups",
		query: []param{
			{"id", params.Id},
		},
	})
}

// GetTitleGroupInfoLiteParams holds the query parameters of GetTitleGroupInfoLite
type GetTitleGroupInfoLiteParams struct {
	Id int32
}

// GetTitleGroupInfoLite sends GET /api/title-groups/lite
func (c *Client) GetTitleGroupInfoLite(ctx context.Context, params GetTitleGroupInfoLiteParams) (*SearchTitleGroupInfo200Response, error) {
	return sendJSON[*SearchTitleGroupInfo200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/title-groups/lite",
		query: []param{
			{"id", params.Id},
		},
	})
}

// LinkSimilarTitleGroups sends POST /api/title-groups/similar
func (c *Client) LinkSimilarTitleGroups(ctx context.Context, similarTitleGroupsLink SimilarTitleGroupsLink) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/title-groups/similar",
		body:   similarTitleGroupsLink,
	})
}

// MergeTitleGroupsParams holds the query parameters of MergeTitleGroups
type MergeTitleGroupsParams struct {
	SourceTitleGroupId int32
	TargetTitleGroupId int32
}

// MergeTitleGroups sends POST /api/title-groups/merge
func (c *Client) MergeTitleGroups(ctx context.Context, params MergeTitleGroupsParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/title-groups/merge",
		query: []param{
			{"source_title_group_id", params.SourceTitleGroupId},
			{"target_title_group_id", params.TargetTitleGroupId},
		},
	})
}

// RefetchTitleGroupPublicRatings Asks the providers for the ratings, and returns the title group's ratings and the failures of the providers
func (c *Client) RefetchTitleGroupPublicRatings(ctx context.Context, refetchTitleGroupPublicRatingsRequest RefetchTitleGroupPublicRatingsRequest) (*RefetchTitleGroupPublicRatings200Response, error) {
	return sendJSON[*RefetchTitleGroupPublicRatings200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/title-groups/public-ratings/refetch",
		body:   refetchTitleGroupPublicRatingsRequest,
	})
}

// UnlinkSimilarTitleGroups sends DELETE /api/title-groups/similar
func (c *Client) UnlinkSimilarTitleGroups(ctx context.Context, similarTitleGroupsLink SimilarTitleGroupsLink) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/title-groups/similar",
		body:   similarTitleGroupsLink,
	})
}
