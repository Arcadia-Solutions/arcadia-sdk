package arcadia

type TorrentActivitiesOverview struct {
	BonusPointsFormula               string `json:"bonus_points_formula"`
	BonusPointsPerDay                int64  `json:"bonus_points_per_day"`
	BonusPointsUpdateIntervalSeconds int64  `json:"bonus_points_update_interval_seconds"`
}
