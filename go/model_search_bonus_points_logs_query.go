package arcadia

import "time"

type SearchBonusPointsLogsQuery struct {
	Actions          string                      `json:"actions"`
	FromDate         time.Time                   `json:"from_date"`
	OrderByColumn    BonusPointsLogOrderByColumn `json:"order_by_column"`
	OrderByDirection OrderByDirection            `json:"order_by_direction"`
	Page             int32                       `json:"page"`
	PageSize         int32                       `json:"page_size"`
	ToDate           time.Time                   `json:"to_date"`
	// user whose logs are searched. searching the logs of another user requires the see_foreign_bonus_points_logs permission
	UserId int32 `json:"user_id"`
}
