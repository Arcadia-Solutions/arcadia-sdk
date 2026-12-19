package arcadia

type EditedForumCategory struct {
	AllowedUserIds       []int32 `json:"allowed_user_ids"`
	Id                   int32   `json:"id"`
	MinimumUserClassName *string `json:"minimum_user_class_name,omitempty"`
	Name                 string  `json:"name"`
}
