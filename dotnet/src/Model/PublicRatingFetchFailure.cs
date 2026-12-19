namespace Arcadia.ApiClient;

/// <summary>A rating a provider failed to answer with when it was refetched.</summary>
public sealed record PublicRatingFetchFailure
{
    /// <summary>the message of the provider, or why it could not be asked</summary>
    [JsonPropertyName("error")]
    public required string Error { get; init; }

    [JsonPropertyName("external_link")]
    public required string ExternalLink { get; init; }
}
