namespace Arcadia.ApiClient;

public sealed record TorrentActivitiesOverview
{
    [JsonPropertyName("bonus_points_formula")]
    public required string BonusPointsFormula { get; init; }

    [JsonPropertyName("bonus_points_per_day")]
    public required long BonusPointsPerDay { get; init; }

    [JsonPropertyName("bonus_points_update_interval_seconds")]
    public required long BonusPointsUpdateIntervalSeconds { get; init; }
}
