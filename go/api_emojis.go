package arcadia

import (
	"context"
	"net/http"
)

// CreateEmojiParams holds the form fields of CreateEmoji
type CreateEmojiParams struct {
	Image            *File
	Name             string
	UnicodeCharacter *string
}

// CreateEmoji sends POST /api/emojis
func (c *Client) CreateEmoji(ctx context.Context, params CreateEmojiParams) (*EditEmoji200Response, error) {
	return sendJSON[*EditEmoji200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/emojis",
		form: []param{
			{"image", params.Image},
			{"name", params.Name},
			{"unicode_character", params.UnicodeCharacter},
		},
	})
}

// DeleteEmojiParams holds the query parameters of DeleteEmoji
type DeleteEmojiParams struct {
	Id int32 // ID of the emoji to delete
}

// DeleteEmoji sends DELETE /api/emojis
func (c *Client) DeleteEmoji(ctx context.Context, params DeleteEmojiParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/emojis",
		query: []param{
			{"id", params.Id},
		},
	})
}

// EditEmojiParams holds the form fields of EditEmoji
type EditEmojiParams struct {
	Id               int32
	Image            *File
	Name             string
	UnicodeCharacter *string
}

// EditEmoji sends PUT /api/emojis
func (c *Client) EditEmoji(ctx context.Context, params EditEmojiParams) (*EditEmoji200Response, error) {
	return sendJSON[*EditEmoji200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/emojis",
		form: []param{
			{"id", params.Id},
			{"image", params.Image},
			{"name", params.Name},
			{"unicode_character", params.UnicodeCharacter},
		},
	})
}

// GetEmojiImage sends GET /api/emojis/{emoji_id}/image
func (c *Client) GetEmojiImage(ctx context.Context, emojiId int32) (*http.Response, error) {
	return c.send(ctx, request{
		method:     http.MethodGet,
		path:       "/api/emojis/{emoji_id}/image",
		pathParams: []param{{"emoji_id", emojiId}},
	})
}

// GetEmojis sends GET /api/emojis
func (c *Client) GetEmojis(ctx context.Context) (*GetEmojis200Response, error) {
	return sendJSON[*GetEmojis200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/emojis",
	})
}

// GetEmojisUsage sends GET /api/emojis/usage
func (c *Client) GetEmojisUsage(ctx context.Context) (*GetEmojisUsage200Response, error) {
	return sendJSON[*GetEmojisUsage200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/emojis/usage",
	})
}

// ReorderEmojis sends PUT /api/emojis/reorder
func (c *Client) ReorderEmojis(ctx context.Context, reorderEmojis ReorderEmojis) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPut,
		path:   "/api/emojis/reorder",
		body:   reorderEmojis,
	})
}

// SetEmojiEnabled sends PUT /api/emojis/enabled
func (c *Client) SetEmojiEnabled(ctx context.Context, emojiEnabledUpdate EmojiEnabledUpdate) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPut,
		path:   "/api/emojis/enabled",
		body:   emojiEnabledUpdate,
	})
}
