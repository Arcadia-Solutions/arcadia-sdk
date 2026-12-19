package arcadia

import "time"

type StaffPmMessage struct {
	Content     string    `json:"content"`
	CreatedAt   time.Time `json:"created_at"`
	CreatedById int32     `json:"created_by_id"`
	Id          int64     `json:"id"`
	StaffPmId   int64     `json:"staff_pm_id"`
}
