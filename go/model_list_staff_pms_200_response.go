package arcadia

type ListStaffPMs200Response struct {
	Data        []StaffPmOverview `json:"data"`
	SideEffects []SideEffect      `json:"side_effects"`
}
