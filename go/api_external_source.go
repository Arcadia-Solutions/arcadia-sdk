package arcadia

import (
	"context"
	"net/http"
)

// GetExternalSourceDataParams holds the query parameters of GetExternalSourceData
type GetExternalSourceDataParams struct {
	Url         string       // The url of the resource on the external source, or its identifier for the sources that have no url (the isbn of a book, for example).
	ContentType *ContentType // The content type the uploader picked before pasting the url.
}

// GetExternalSourceData Gets the data of a resource from an external source, be it one bundled with arcadia or one provided by a plugin declared by the instance administrator.
func (c *Client) GetExternalSourceData(ctx context.Context, sourceId string, params GetExternalSourceDataParams) (*GetExternalSourceData200Response, error) {
	return sendJSON[*GetExternalSourceData200Response](ctx, c, request{
		method:     http.MethodGet,
		path:       "/api/external-sources/{source_id}",
		pathParams: []param{{"source_id", sourceId}},
		query: []param{
			{"url", params.Url},
			{"content_type", params.ContentType},
		},
	})
}
