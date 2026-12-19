package arcadia

type UserCreatedForumCategory struct {
	AllowedUserIds       []int32 `json:"allowed_user_ids"`
	MinimumUserClassName *string `json:"minimum_user_class_name,omitempty"`
	Name                 string  `json:"name"`
}
