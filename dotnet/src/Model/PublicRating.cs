namespace Arcadia.ApiClient;

/// <summary>A title group's rating on an external website, on the scale of that website.</summary>
public sealed record PublicRating
{
    [JsonPropertyName("collected_at")]
    public required DateTimeOffset CollectedAt { get; init; }

    [JsonPropertyName("external_link")]
    public required string ExternalLink { get; init; }

    /// <summary>the average rating, on the scale of the website</summary>
    [JsonPropertyName("rating")]
    public required double Rating { get; init; }

    [JsonPropertyName("votes")]
    public required long Votes { get; init; }
}
