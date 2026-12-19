namespace Arcadia.ApiClient;

public sealed record GetArtistTitleGroupsSubscriptions200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsArtistSubscription Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
