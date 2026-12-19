namespace Arcadia.ApiClient;

/// <summary>The icon displayed next to the ratings greater than or equal to `minimum_rating`, up to the next threshold.</summary>
public sealed record RatingIcon
{
    [JsonPropertyName("icon_url")]
    public required string IconUrl { get; init; }

    [JsonPropertyName("minimum_rating")]
    public required int MinimumRating { get; init; }
}
