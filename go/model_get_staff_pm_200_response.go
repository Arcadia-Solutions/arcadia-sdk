package arcadia

type GetStaffPM200Response struct {
	Data        StaffPmHierarchy `json:"data"`
	SideEffects []SideEffect     `json:"side_effects"`
}
