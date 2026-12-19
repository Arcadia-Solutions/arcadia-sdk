package arcadia

type CreateStaffPMMessage201Response struct {
	Data        StaffPmMessage `json:"data"`
	SideEffects []SideEffect   `json:"side_effects"`
}
