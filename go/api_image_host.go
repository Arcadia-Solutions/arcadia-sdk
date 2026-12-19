package arcadia

import (
	"context"
	"net/http"
)

// UploadImageParams holds the form fields of UploadImage
type UploadImageParams struct {
	Image File
}

// UploadImage sends POST /api/image-host/upload
func (c *Client) UploadImage(ctx context.Context, params UploadImageParams) (*UploadImage200Response, error) {
	return sendJSON[*UploadImage200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/image-host/upload",
		form: []param{
			{"image", params.Image},
		},
	})
}
