namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<BonusPointsLogAction>))]
public enum BonusPointsLogAction
{
    [JsonStringEnumMemberName("snatch_cost_deduction")]
    SnatchCostDeduction,
    [JsonStringEnumMemberName("snatch_cost_received_as_uploader")]
    SnatchCostReceivedAsUploader,
    [JsonStringEnumMemberName("snatch_cost_received_as_seeder")]
    SnatchCostReceivedAsSeeder,
    [JsonStringEnumMemberName("torrent_upload_reward")]
    TorrentUploadReward,
    [JsonStringEnumMemberName("torrent_request_vote_spent")]
    TorrentRequestVoteSpent,
    [JsonStringEnumMemberName("torrent_request_fill_reward")]
    TorrentRequestFillReward,
    [JsonStringEnumMemberName("torrent_request_vote_refund")]
    TorrentRequestVoteRefund,
    [JsonStringEnumMemberName("torrent_request_unfill_clawback")]
    TorrentRequestUnfillClawback,
    [JsonStringEnumMemberName("gift_sent")]
    GiftSent,
    [JsonStringEnumMemberName("gift_received")]
    GiftReceived,
    [JsonStringEnumMemberName("seedtime_reward")]
    SeedtimeReward,
    [JsonStringEnumMemberName("side_effect_reward")]
    SideEffectReward,
    [JsonStringEnumMemberName("shop_purchase_upload")]
    ShopPurchaseUpload,
    [JsonStringEnumMemberName("shop_purchase_freeleech_tokens")]
    ShopPurchaseFreeleechTokens,
    [JsonStringEnumMemberName("shop_purchase_promotion")]
    ShopPurchasePromotion,
    [JsonStringEnumMemberName("advent_calendar_door_reward")]
    AdventCalendarDoorReward,
}
