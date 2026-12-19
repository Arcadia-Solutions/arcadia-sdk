package arcadia

type GetUserStaffNotes200Response struct {
	Data        []UserStaffNoteWithAuthor `json:"data"`
	SideEffects []SideEffect              `json:"side_effects"`
}
