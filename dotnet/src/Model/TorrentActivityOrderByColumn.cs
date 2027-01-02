namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<TorrentActivityOrderByColumn>))]
public enum TorrentActivityOrderByColumn
{
    [JsonStringEnumMemberName("grabbed_at")]
    GrabbedAt,
    [JsonStringEnumMemberName("total_seed_time")]
    TotalSeedTime,
    [JsonStringEnumMemberName("uploaded")]
    Uploaded,
    [JsonStringEnumMemberName("downloaded")]
    Downloaded,
    [JsonStringEnumMemberName("torrent_size")]
    TorrentSize,
    [JsonStringEnumMemberName("torrent_seeders")]
    TorrentSeeders,
    [JsonStringEnumMemberName("bonus_points")]
    BonusPoints,
    [JsonStringEnumMemberName("bonus_points_per_day")]
    BonusPointsPerDay,
    [JsonStringEnumMemberName("first_seen_seeding_at")]
    FirstSeenSeedingAt,
    [JsonStringEnumMemberName("last_seen_seeding_at")]
    LastSeenSeedingAt,
}
