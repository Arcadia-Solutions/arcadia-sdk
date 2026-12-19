package arcadia

import "time"

type UserStatsDataPoint struct {
	Count  int64     `json:"count"`
	Period time.Time `json:"period"`
}
