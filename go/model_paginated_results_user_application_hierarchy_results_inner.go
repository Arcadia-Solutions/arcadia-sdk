package arcadia

import "time"

type PaginatedResultsUserApplicationHierarchyResultsInner struct {
	AppliedFromIp string                `json:"applied_from_ip"`
	Body          string                `json:"body"`
	CreatedAt     time.Time             `json:"created_at"`
	Email         string                `json:"email"`
	Id            int64                 `json:"id"`
	Referral      string                `json:"referral"`
	StaffNote     string                `json:"staff_note"`
	Status        UserApplicationStatus `json:"status"`
	User          *UserLite             `json:"user,omitempty"`
}
