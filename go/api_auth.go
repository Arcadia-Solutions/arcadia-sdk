package arcadia

import (
	"context"
	"net/http"
)

// IRCAuthCallback sends POST /api/auth/irc
func (c *Client) IRCAuthCallback(ctx context.Context, ircAuthRequest IrcAuthRequest) (*IRCAuthCallback200Response, error) {
	return sendJSON[*IRCAuthCallback200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/auth/irc",
		body:   ircAuthRequest,
	})
}

// Login sends POST /api/auth/login
func (c *Client) Login(ctx context.Context, login Login) (*Login200Response, error) {
	return sendJSON[*Login200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/auth/login",
		body:   login,
	})
}

// Logout sends POST /api/auth/logout
func (c *Client) Logout(ctx context.Context) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/auth/logout",
	})
}

// RefreshToken sends POST /api/auth/refresh-token
func (c *Client) RefreshToken(ctx context.Context, refreshToken RefreshToken) (*Login200Response, error) {
	return sendJSON[*Login200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/auth/refresh-token",
		body:   refreshToken,
	})
}

// Register sends POST /api/auth/register
func (c *Client) Register(ctx context.Context, register Register) (*Register200Response, error) {
	return sendJSON[*Register200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/auth/register",
		body:   register,
	})
}

// ResetPassword sends POST /api/auth/reset-password
func (c *Client) ResetPassword(ctx context.Context, userResetPassword UserResetPassword) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/auth/reset-password",
		body:   userResetPassword,
	})
}
