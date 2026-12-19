namespace Arcadia.ApiClient;

public sealed record RefetchTitleGroupPublicRatings200Response
{
    [JsonPropertyName("data")]
    public required RefetchTitleGroupPublicRatingsResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
