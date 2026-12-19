namespace Arcadia.ApiClient;

public sealed record PaginatedResultsTorrentActivityAndUserResultsInner
{
    [JsonPropertyName("bonus_points")]
    public required long BonusPoints { get; init; }

    [JsonPropertyName("downloaded")]
    public required long Downloaded { get; init; }

    [JsonPropertyName("real_downloaded")]
    public required long RealDownloaded { get; init; }

    [JsonPropertyName("real_uploaded")]
    public required long RealUploaded { get; init; }

    [JsonPropertyName("seeder")]
    public required bool Seeder { get; init; }

    [JsonPropertyName("total_seed_time")]
    public required long TotalSeedTime { get; init; }

    [JsonPropertyName("uploaded")]
    public required long Uploaded { get; init; }

    [JsonPropertyName("user")]
    public required UserLite User { get; init; }

    [JsonPropertyName("completed_at")]
    public DateTimeOffset? CompletedAt { get; init; }

    [JsonPropertyName("first_seen_seeding_at")]
    public DateTimeOffset? FirstSeenSeedingAt { get; init; }

    [JsonPropertyName("grabbed_at")]
    public DateTimeOffset? GrabbedAt { get; init; }

    [JsonPropertyName("last_seen_seeding_at")]
    public DateTimeOffset? LastSeenSeedingAt { get; init; }
}
