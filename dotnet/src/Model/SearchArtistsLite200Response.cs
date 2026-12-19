namespace Arcadia.ApiClient;

public sealed record SearchArtistsLite200Response
{
    [JsonPropertyName("data")]
    public required List<ArtistLite> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
