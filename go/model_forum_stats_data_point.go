package arcadia

import "time"

type ForumStatsDataPoint struct {
	AttributeValue     *string   `json:"attribute_value,omitempty"`
	Count              int64     `json:"count"`
	Period             time.Time `json:"period"`
	TotalContentLength int64     `json:"total_content_length"`
}
