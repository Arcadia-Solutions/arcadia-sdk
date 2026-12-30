package arcadia

// TopPeriod The periods end now, `last_day` is the last 24 hours
type TopPeriod string

const (
	TopPeriodLastDay   TopPeriod = "last_day"
	TopPeriodLastWeek  TopPeriod = "last_week"
	TopPeriodLastMonth TopPeriod = "last_month"
	TopPeriodLastYear  TopPeriod = "last_year"
	TopPeriodAllTime   TopPeriod = "all_time"
)
