use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum BonusPointsLogAction {
    #[default]
    #[serde(rename = "snatch_cost_deduction")]
    SnatchCostDeduction,
    #[serde(rename = "snatch_cost_received_as_uploader")]
    SnatchCostReceivedAsUploader,
    #[serde(rename = "snatch_cost_received_as_seeder")]
    SnatchCostReceivedAsSeeder,
    #[serde(rename = "torrent_upload_reward")]
    TorrentUploadReward,
    #[serde(rename = "torrent_request_vote_spent")]
    TorrentRequestVoteSpent,
    #[serde(rename = "torrent_request_fill_reward")]
    TorrentRequestFillReward,
    #[serde(rename = "torrent_request_vote_refund")]
    TorrentRequestVoteRefund,
    #[serde(rename = "torrent_request_unfill_clawback")]
    TorrentRequestUnfillClawback,
    #[serde(rename = "gift_sent")]
    GiftSent,
    #[serde(rename = "gift_received")]
    GiftReceived,
    #[serde(rename = "seedtime_reward")]
    SeedtimeReward,
    #[serde(rename = "side_effect_reward")]
    SideEffectReward,
    #[serde(rename = "shop_purchase_upload")]
    ShopPurchaseUpload,
    #[serde(rename = "shop_purchase_freeleech_tokens")]
    ShopPurchaseFreeleechTokens,
    #[serde(rename = "shop_purchase_promotion")]
    ShopPurchasePromotion,
    #[serde(rename = "advent_calendar_door_reward")]
    AdventCalendarDoorReward,
}

impl std::fmt::Display for BonusPointsLogAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::SnatchCostDeduction => "snatch_cost_deduction",
            Self::SnatchCostReceivedAsUploader => "snatch_cost_received_as_uploader",
            Self::SnatchCostReceivedAsSeeder => "snatch_cost_received_as_seeder",
            Self::TorrentUploadReward => "torrent_upload_reward",
            Self::TorrentRequestVoteSpent => "torrent_request_vote_spent",
            Self::TorrentRequestFillReward => "torrent_request_fill_reward",
            Self::TorrentRequestVoteRefund => "torrent_request_vote_refund",
            Self::TorrentRequestUnfillClawback => "torrent_request_unfill_clawback",
            Self::GiftSent => "gift_sent",
            Self::GiftReceived => "gift_received",
            Self::SeedtimeReward => "seedtime_reward",
            Self::SideEffectReward => "side_effect_reward",
            Self::ShopPurchaseUpload => "shop_purchase_upload",
            Self::ShopPurchaseFreeleechTokens => "shop_purchase_freeleech_tokens",
            Self::ShopPurchasePromotion => "shop_purchase_promotion",
            Self::AdventCalendarDoorReward => "advent_calendar_door_reward",
        })
    }
}
