namespace Arcadia.ApiClient;

public sealed record GetCollageSubscriptions200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsCollageSubscription Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
