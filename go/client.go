package arcadia

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"mime/multipart"
	"net/http"
	"net/url"
	"reflect"
	"strings"
)

// Client sends requests to an Arcadia instance
type Client struct {
	// BaseURL is the URL of the instance, without a trailing slash
	BaseURL string
	// Header is sent with every request, such as an api-key or an Authorization header
	Header http.Header
	// HTTPClient sends the requests, http.DefaultClient when nil
	HTTPClient *http.Client
}

// File is a file sent in a multipart form
type File struct {
	Name    string
	Content io.Reader
}

// ResponseError is returned when the server answers with a client or server error status
type ResponseError struct {
	StatusCode int
	Body       []byte
}

func (e *ResponseError) Error() string {
	return fmt.Sprintf("server answered %d: %s", e.StatusCode, e.Body)
}

// param is a path, query or form parameter
type param struct {
	name  string
	value any
}

type request struct {
	method     string
	path       string
	pathParams []param
	query      []param
	body       any
	form       []param
}

// flatten dereferences the pointers of params, leaving out the nil ones, and repeats the slices
// once per item
func flatten(params []param) []param {
	var flat []param
	for _, p := range params {
		v := reflect.ValueOf(p.value)
		if v.Kind() == reflect.Pointer {
			if v.IsNil() {
				continue
			}
			v = v.Elem()
		}
		if v.Kind() == reflect.Slice {
			for i := range v.Len() {
				flat = append(flat, param{p.name, v.Index(i).Interface()})
			}
		} else {
			flat = append(flat, param{p.name, v.Interface()})
		}
	}
	return flat
}

// format writes a parameter as it is in JSON, without the quotes of strings
func format(value any) string {
	if s, ok := value.(string); ok {
		return s
	}
	encoded, err := json.Marshal(value)
	if err != nil {
		panic(err) // parameters are strings, numbers, booleans, enums and times
	}
	var s string
	if json.Unmarshal(encoded, &s) == nil {
		return s
	}
	return string(encoded)
}

func encodeForm(params []param) (*bytes.Buffer, string, error) {
	var buf bytes.Buffer
	w := multipart.NewWriter(&buf)
	for _, p := range flatten(params) {
		file, isFile := p.value.(File)
		if !isFile {
			if err := w.WriteField(p.name, format(p.value)); err != nil {
				return nil, "", err
			}
			continue
		}
		part, err := w.CreateFormFile(p.name, file.Name)
		if err != nil {
			return nil, "", err
		}
		if _, err := io.Copy(part, file.Content); err != nil {
			return nil, "", err
		}
	}
	return &buf, w.FormDataContentType(), w.Close()
}

// send sends the request, turning client and server error statuses into a *ResponseError
func (c *Client) send(ctx context.Context, r request) (*http.Response, error) {
	path := r.path
	for _, p := range r.pathParams {
		path = strings.Replace(path, "{"+p.name+"}", url.PathEscape(format(p.value)), 1)
	}
	query := url.Values{}
	for _, p := range flatten(r.query) {
		query.Add(p.name, format(p.value))
	}
	if len(query) > 0 {
		path += "?" + query.Encode()
	}

	var body io.Reader
	var contentType string
	if r.form != nil {
		form, formContentType, err := encodeForm(r.form)
		if err != nil {
			return nil, err
		}
		body, contentType = form, formContentType
	} else if r.body != nil {
		encoded, err := json.Marshal(r.body)
		if err != nil {
			return nil, err
		}
		body, contentType = bytes.NewReader(encoded), "application/json"
	}

	req, err := http.NewRequestWithContext(ctx, r.method, c.BaseURL+path, body)
	if err != nil {
		return nil, err
	}
	if c.Header != nil {
		req.Header = c.Header.Clone()
	}
	if contentType != "" {
		req.Header.Set("Content-Type", contentType)
	}
	client := c.HTTPClient
	if client == nil {
		client = http.DefaultClient
	}
	resp, err := client.Do(req)
	if err != nil {
		return nil, err
	}
	if resp.StatusCode >= 400 {
		defer resp.Body.Close()
		content, err := io.ReadAll(resp.Body)
		if err != nil {
			return nil, err
		}
		return nil, &ResponseError{StatusCode: resp.StatusCode, Body: content}
	}
	return resp, nil
}

func (c *Client) sendNoContent(ctx context.Context, r request) error {
	resp, err := c.send(ctx, r)
	if err != nil {
		return err
	}
	return resp.Body.Close()
}

func sendJSON[T any](ctx context.Context, c *Client, r request) (T, error) {
	var out T
	resp, err := c.send(ctx, r)
	if err != nil {
		return out, err
	}
	defer resp.Body.Close()
	if err := json.NewDecoder(resp.Body).Decode(&out); err != nil {
		var zero T
		return zero, err
	}
	return out, nil
}
