namespace Arcadia.ApiClient;

public sealed record CollageEnriched
{
    [JsonPropertyName("collage")]
    public required Collage Collage { get; init; }

    [JsonPropertyName("is_subscribed")]
    public required bool IsSubscribed { get; init; }

    [JsonPropertyName("title_group_stats")]
    public required TitleGroupStatsResponse TitleGroupStats { get; init; }
}
