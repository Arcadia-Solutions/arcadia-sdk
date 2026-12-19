package arcadia

type StatsInterval string

const (
	StatsIntervalHour  StatsInterval = "hour"
	StatsIntervalDay   StatsInterval = "day"
	StatsIntervalWeek  StatsInterval = "week"
	StatsIntervalMonth StatsInterval = "month"
	StatsIntervalYear  StatsInterval = "year"
)
