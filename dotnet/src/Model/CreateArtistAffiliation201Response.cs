namespace Arcadia.ApiClient;

public sealed record CreateArtistAffiliation201Response
{
    [JsonPropertyName("data")]
    public required List<AffiliatedArtistHierarchy> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
