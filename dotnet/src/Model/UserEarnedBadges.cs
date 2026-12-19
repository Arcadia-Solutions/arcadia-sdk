namespace Arcadia.ApiClient;

public sealed record UserEarnedBadges
{
    [JsonPropertyName("earned_badges")]
    public required List<UserEarnedBadgeWithDetails> EarnedBadges { get; init; }

    [JsonPropertyName("user")]
    public required UserLite User { get; init; }
}
