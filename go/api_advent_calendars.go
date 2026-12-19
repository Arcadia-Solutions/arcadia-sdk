package arcadia

import (
	"context"
	"net/http"
)

// CreateAdventCalendar sends POST /api/advent-calendars
func (c *Client) CreateAdventCalendar(ctx context.Context, userCreatedAdventCalendar UserCreatedAdventCalendar) (*CreateAdventCalendar200Response, error) {
	return sendJSON[*CreateAdventCalendar200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/advent-calendars",
		body:   userCreatedAdventCalendar,
	})
}

// DeleteAdventCalendar sends DELETE /api/advent-calendars/{id}
func (c *Client) DeleteAdventCalendar(ctx context.Context, id int32) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/advent-calendars/{id}",
		pathParams: []param{{"id", id}},
	})
}

// EditAdventCalendar sends PUT /api/advent-calendars/{id}
func (c *Client) EditAdventCalendar(ctx context.Context, id int32, userCreatedAdventCalendar UserCreatedAdventCalendar) (*CreateAdventCalendar200Response, error) {
	return sendJSON[*CreateAdventCalendar200Response](ctx, c, request{
		method:     http.MethodPut,
		path:       "/api/advent-calendars/{id}",
		pathParams: []param{{"id", id}},
		body:       userCreatedAdventCalendar,
	})
}

// GetAdventCalendar sends GET /api/advent-calendars/{id}
func (c *Client) GetAdventCalendar(ctx context.Context, id int32) (*CreateAdventCalendar200Response, error) {
	return sendJSON[*CreateAdventCalendar200Response](ctx, c, request{
		method:     http.MethodGet,
		path:       "/api/advent-calendars/{id}",
		pathParams: []param{{"id", id}},
	})
}

// GetAdventCalendarDoorStatsParams holds the query parameters of GetAdventCalendarDoorStats
type GetAdventCalendarDoorStatsParams struct {
	Username         string
	OrderByColumn    AdventCalendarDoorOpenerOrderByColumn
	OrderByDirection OrderByDirection
	Page             int32
	PageSize         int32
}

// GetAdventCalendarDoorStats sends GET /api/advent-calendars/doors/{door_id}/stats
func (c *Client) GetAdventCalendarDoorStats(ctx context.Context, doorId int32, params GetAdventCalendarDoorStatsParams) (*GetAdventCalendarDoorStats200Response, error) {
	return sendJSON[*GetAdventCalendarDoorStats200Response](ctx, c, request{
		method:     http.MethodGet,
		path:       "/api/advent-calendars/doors/{door_id}/stats",
		pathParams: []param{{"door_id", doorId}},
		query: []param{
			{"username", params.Username},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}

// GetPublishedAdventCalendar sends GET /api/advent-calendars/published
func (c *Client) GetPublishedAdventCalendar(ctx context.Context) (*GetPublishedAdventCalendar200Response, error) {
	return sendJSON[*GetPublishedAdventCalendar200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/advent-calendars/published",
	})
}

// ListAdventCalendars sends GET /api/advent-calendars
func (c *Client) ListAdventCalendars(ctx context.Context) (*ListAdventCalendars200Response, error) {
	return sendJSON[*ListAdventCalendars200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/advent-calendars",
	})
}

// OpenAdventCalendarDoor sends POST /api/advent-calendars/doors/{door_id}/open
func (c *Client) OpenAdventCalendarDoor(ctx context.Context, doorId int32, adventCalendarDoorOpeningAttempt AdventCalendarDoorOpeningAttempt) (*OpenAdventCalendarDoor200Response, error) {
	return sendJSON[*OpenAdventCalendarDoor200Response](ctx, c, request{
		method:     http.MethodPost,
		path:       "/api/advent-calendars/doors/{door_id}/open",
		pathParams: []param{{"door_id", doorId}},
		body:       adventCalendarDoorOpeningAttempt,
	})
}

// ResetOwnAdventCalendarProgress sends DELETE /api/advent-calendars/{id}/progress
func (c *Client) ResetOwnAdventCalendarProgress(ctx context.Context, id int32) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/advent-calendars/{id}/progress",
		pathParams: []param{{"id", id}},
	})
}
