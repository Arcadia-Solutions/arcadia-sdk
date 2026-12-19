package arcadia

import "time"

type StaffPmMessageHierarchyLite struct {
	CreatedAt time.Time      `json:"created_at"`
	CreatedBy UserLiteAvatar `json:"created_by"`
}
