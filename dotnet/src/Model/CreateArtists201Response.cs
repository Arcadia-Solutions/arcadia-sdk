namespace Arcadia.ApiClient;

public sealed record CreateArtists201Response
{
    [JsonPropertyName("data")]
    public required List<Artist> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
