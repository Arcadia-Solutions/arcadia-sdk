package arcadia

import "time"

type StaffPmOverview struct {
	CreatedAt   time.Time                   `json:"created_at"`
	CreatedBy   UserLiteAvatar              `json:"created_by"`
	Id          int64                       `json:"id"`
	LastMessage StaffPmMessageHierarchyLite `json:"last_message"`
	Resolved    bool                        `json:"resolved"`
	Subject     string                      `json:"subject"`
}
