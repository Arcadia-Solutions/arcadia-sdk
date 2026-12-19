package arcadia

import "time"

type StaffPmHierarchy struct {
	CreatedAt time.Time                 `json:"created_at"`
	CreatedBy UserLiteAvatar            `json:"created_by"`
	Id        int64                     `json:"id"`
	Messages  []StaffPmMessageHierarchy `json:"messages"`
	Resolved  bool                      `json:"resolved"`
	Subject   string                    `json:"subject"`
}
