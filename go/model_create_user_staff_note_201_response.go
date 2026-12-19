package arcadia

type CreateUserStaffNote201Response struct {
	Data        UserStaffNoteWithAuthor `json:"data"`
	SideEffects []SideEffect            `json:"side_effects"`
}
