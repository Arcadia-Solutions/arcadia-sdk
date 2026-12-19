namespace Arcadia.ApiClient;

public sealed record GetArtist200Response
{
    [JsonPropertyName("data")]
    public required ArtistEnriched Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
