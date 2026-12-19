namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<TorrentActivityOfTorrentOrderByColumn>))]
public enum TorrentActivityOfTorrentOrderByColumn
{
    [JsonStringEnumMemberName("username")]
    Username,
    [JsonStringEnumMemberName("seeder")]
    Seeder,
    [JsonStringEnumMemberName("uploaded")]
    Uploaded,
    [JsonStringEnumMemberName("real_uploaded")]
    RealUploaded,
    [JsonStringEnumMemberName("downloaded")]
    Downloaded,
    [JsonStringEnumMemberName("real_downloaded")]
    RealDownloaded,
    [JsonStringEnumMemberName("total_seed_time")]
    TotalSeedTime,
    [JsonStringEnumMemberName("bonus_points")]
    BonusPoints,
    [JsonStringEnumMemberName("grabbed_at")]
    GrabbedAt,
    [JsonStringEnumMemberName("completed_at")]
    CompletedAt,
    [JsonStringEnumMemberName("first_seen_seeding_at")]
    FirstSeenSeedingAt,
    [JsonStringEnumMemberName("last_seen_seeding_at")]
    LastSeenSeedingAt,
}
