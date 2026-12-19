package arcadia

type DisplayedTopBarStats string

const (
	DisplayedTopBarStatsUploaded           DisplayedTopBarStats = "uploaded"
	DisplayedTopBarStatsDownloaded         DisplayedTopBarStats = "downloaded"
	DisplayedTopBarStatsRatio              DisplayedTopBarStats = "ratio"
	DisplayedTopBarStatsTorrents           DisplayedTopBarStats = "torrents"
	DisplayedTopBarStatsForumPosts         DisplayedTopBarStats = "forum_posts"
	DisplayedTopBarStatsSeeding            DisplayedTopBarStats = "seeding"
	DisplayedTopBarStatsLeeching           DisplayedTopBarStats = "leeching"
	DisplayedTopBarStatsSeedingSize        DisplayedTopBarStats = "seeding_size"
	DisplayedTopBarStatsAverageSeedingTime DisplayedTopBarStats = "average_seeding_time"
	DisplayedTopBarStatsBonusPoints        DisplayedTopBarStats = "bonus_points"
	DisplayedTopBarStatsFreeleechTokens    DisplayedTopBarStats = "freeleech_tokens"
	DisplayedTopBarStatsCurrentStreak      DisplayedTopBarStats = "current_streak"
)
