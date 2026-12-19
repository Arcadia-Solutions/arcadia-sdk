package arcadia

type UserCreatedStaffPm struct {
	FirstMessage UserCreatedStaffPmMessage `json:"first_message"`
	Subject      string                    `json:"subject"`
}
