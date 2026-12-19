namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<DisplayedTopBarStats>))]
public enum DisplayedTopBarStats
{
    [JsonStringEnumMemberName("uploaded")]
    Uploaded,
    [JsonStringEnumMemberName("downloaded")]
    Downloaded,
    [JsonStringEnumMemberName("ratio")]
    Ratio,
    [JsonStringEnumMemberName("torrents")]
    Torrents,
    [JsonStringEnumMemberName("forum_posts")]
    ForumPosts,
    [JsonStringEnumMemberName("seeding")]
    Seeding,
    [JsonStringEnumMemberName("leeching")]
    Leeching,
    [JsonStringEnumMemberName("seeding_size")]
    SeedingSize,
    [JsonStringEnumMemberName("average_seeding_time")]
    AverageSeedingTime,
    [JsonStringEnumMemberName("bonus_points")]
    BonusPoints,
    [JsonStringEnumMemberName("freeleech_tokens")]
    FreeleechTokens,
    [JsonStringEnumMemberName("current_streak")]
    CurrentStreak,
}
