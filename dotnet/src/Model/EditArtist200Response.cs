namespace Arcadia.ApiClient;

public sealed record EditArtist200Response
{
    [JsonPropertyName("data")]
    public required Artist Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
