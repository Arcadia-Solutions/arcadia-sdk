package arcadia

import "time"

// UserStaffNoteWithAuthor A note a staff member left on the profile of a user, along with the member of the staff who wrote it.
type UserStaffNoteWithAuthor struct {
	AuthorId       int32     `json:"author_id"`
	AuthorUsername string    `json:"author_username"`
	Content        string    `json:"content"`
	CreatedAt      time.Time `json:"created_at"`
	Id             int64     `json:"id"`
	UserId         int32     `json:"user_id"`
}
