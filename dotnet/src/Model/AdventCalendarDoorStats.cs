namespace Arcadia.ApiClient;

public sealed record AdventCalendarDoorStats
{
    [JsonPropertyName("openers")]
    public required PaginatedResultsAdventCalendarDoorOpener Openers { get; init; }

    /// <summary>amount of users who opened the door, regardless of the username filter</summary>
    [JsonPropertyName("opening_count")]
    public required long OpeningCount { get; init; }

    [JsonPropertyName("reward_totals")]
    public required AdventCalendarDoorRewardTotals RewardTotals { get; init; }
}
