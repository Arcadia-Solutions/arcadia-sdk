namespace Arcadia.ApiClient;

/// <summary>Announce errors that are reported to the user, the other ones are either client bugs or can't be attributed to a user</summary>
[JsonConverter(typeof(JsonStringEnumConverter<AnnounceErrorCode>))]
public enum AnnounceErrorCode
{
    [JsonStringEnumMemberName("torrent_client_not_in_whitelist")]
    TorrentClientNotInWhitelist,
    [JsonStringEnumMemberName("info_hash_not_found")]
    InfoHashNotFound,
    [JsonStringEnumMemberName("torrent_is_deleted")]
    TorrentIsDeleted,
    [JsonStringEnumMemberName("peers_per_torrent_per_user_limit")]
    PeersPerTorrentPerUserLimit,
    [JsonStringEnumMemberName("snatch_limit_reached")]
    SnatchLimitReached,
    [JsonStringEnumMemberName("insufficient_bonus_points")]
    InsufficientBonusPoints,
}
