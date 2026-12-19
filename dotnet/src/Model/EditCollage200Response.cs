namespace Arcadia.ApiClient;

public sealed record EditCollage200Response
{
    [JsonPropertyName("data")]
    public required Collage Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
