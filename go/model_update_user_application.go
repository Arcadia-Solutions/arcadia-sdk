package arcadia

type UpdateUserApplication struct {
	Status            UserApplicationStatus `json:"status"`
	UserApplicationId int64                 `json:"user_application_id"`
}
