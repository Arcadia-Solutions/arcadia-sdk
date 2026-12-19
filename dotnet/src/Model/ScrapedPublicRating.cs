namespace Arcadia.ApiClient;

/// <summary>A rating returned by an external source plugin along with the title.</summary>
public sealed record ScrapedPublicRating
{
    /// <summary>one of the title group's `external_links`, as cleaned by the plugin</summary>
    [JsonPropertyName("external_link")]
    public required string ExternalLink { get; init; }

    [JsonPropertyName("rating")]
    public required double Rating { get; init; }

    [JsonPropertyName("votes")]
    public required long Votes { get; init; }
}
