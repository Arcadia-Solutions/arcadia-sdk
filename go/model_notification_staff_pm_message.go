package arcadia

import "time"

type NotificationStaffPmMessage struct {
	CreatedAt        time.Time `json:"created_at"`
	Id               int64     `json:"id"`
	ReadStatus       bool      `json:"read_status"`
	StaffPmId        int64     `json:"staff_pm_id"`
	StaffPmMessageId int64     `json:"staff_pm_message_id"`
	StaffPmSubject   string    `json:"staff_pm_subject"`
}
