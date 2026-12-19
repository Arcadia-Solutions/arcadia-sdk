namespace Arcadia.ApiClient;

public sealed record CreateArtistAffiliation200Response
{
    [JsonPropertyName("data")]
    public required List<AffiliatedArtistHierarchy> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
