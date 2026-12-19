package arcadia

import "time"

type APIKey struct {
	CreatedAt  time.Time     `json:"created_at"`
	Id         int64         `json:"id"`
	LastFour   string        `json:"last_four"`
	LastUsedAt *time.Time    `json:"last_used_at,omitempty"`
	Name       string        `json:"name"`
	Scopes     []APIKeyScope `json:"scopes"`
}
