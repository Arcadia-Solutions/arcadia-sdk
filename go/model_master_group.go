package arcadia

import "time"

type MasterGroup struct {
	CreatedAt   time.Time `json:"created_at"`
	CreatedById int32     `json:"created_by_id"`
	// the links shared by all the title groups of the master group
	ExternalLinks []string  `json:"external_links"`
	Id            int32     `json:"id"`
	Name          *string   `json:"name,omitempty"`
	UpdatedAt     time.Time `json:"updated_at"`
}
