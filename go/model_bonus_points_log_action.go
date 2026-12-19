package arcadia

type BonusPointsLogAction string

const (
	BonusPointsLogActionSnatchCostDeduction          BonusPointsLogAction = "snatch_cost_deduction"
	BonusPointsLogActionSnatchCostReceivedAsUploader BonusPointsLogAction = "snatch_cost_received_as_uploader"
	BonusPointsLogActionSnatchCostReceivedAsSeeder   BonusPointsLogAction = "snatch_cost_received_as_seeder"
	BonusPointsLogActionTorrentUploadReward          BonusPointsLogAction = "torrent_upload_reward"
	BonusPointsLogActionTorrentRequestVoteSpent      BonusPointsLogAction = "torrent_request_vote_spent"
	BonusPointsLogActionTorrentRequestFillReward     BonusPointsLogAction = "torrent_request_fill_reward"
	BonusPointsLogActionTorrentRequestVoteRefund     BonusPointsLogAction = "torrent_request_vote_refund"
	BonusPointsLogActionTorrentRequestUnfillClawback BonusPointsLogAction = "torrent_request_unfill_clawback"
	BonusPointsLogActionGiftSent                     BonusPointsLogAction = "gift_sent"
	BonusPointsLogActionGiftReceived                 BonusPointsLogAction = "gift_received"
	BonusPointsLogActionSeedtimeReward               BonusPointsLogAction = "seedtime_reward"
	BonusPointsLogActionSideEffectReward             BonusPointsLogAction = "side_effect_reward"
	BonusPointsLogActionShopPurchaseUpload           BonusPointsLogAction = "shop_purchase_upload"
	BonusPointsLogActionShopPurchaseFreeleechTokens  BonusPointsLogAction = "shop_purchase_freeleech_tokens"
	BonusPointsLogActionShopPurchasePromotion        BonusPointsLogAction = "shop_purchase_promotion"
	BonusPointsLogActionAdventCalendarDoorReward     BonusPointsLogAction = "advent_calendar_door_reward"
)
