package arcadia

import "time"

// ForumCategoryEnriched A forum category along with the users allowed in it regardless of their class
type ForumCategoryEnriched struct {
	CreatedAt   time.Time `json:"created_at"`
	CreatedById int32     `json:"created_by_id"`
	Id          int32     `json:"id"`
	// only users of this class or of a class promoted from it see the category, every class when null
	MinimumUserClassName *string    `json:"minimum_user_class_name,omitempty"`
	Name                 string     `json:"name"`
	SortOrder            int32      `json:"sort_order"`
	AllowedUsers         []UserLite `json:"allowed_users"`
}
