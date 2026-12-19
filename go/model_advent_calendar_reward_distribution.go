package arcadia

type AdventCalendarRewardDistribution string

const (
	AdventCalendarRewardDistributionLinear      AdventCalendarRewardDistribution = "linear"
	AdventCalendarRewardDistributionGaussian    AdventCalendarRewardDistribution = "gaussian"
	AdventCalendarRewardDistributionLogarithmic AdventCalendarRewardDistribution = "logarithmic"
)
