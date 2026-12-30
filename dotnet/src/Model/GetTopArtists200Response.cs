namespace Arcadia.ApiClient;

public sealed record GetTopArtists200Response
{
    [JsonPropertyName("data")]
    public required List<TopArtist> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
