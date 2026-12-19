namespace Arcadia.ApiClient;

public sealed record FetchMissingPublicRatings200Response
{
    [JsonPropertyName("data")]
    public required FetchMissingPublicRatingsResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
