namespace Arcadia.ApiClient;

public sealed record FetchMissingPublicRatingsResponse
{
    /// <summary>the (external link, provider) rows created or reassigned to another provider, the provider never having been asked about the link</summary>
    [JsonPropertyName("created_ratings_amount")]
    public required long CreatedRatingsAmount { get; init; }
}
