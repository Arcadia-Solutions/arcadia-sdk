namespace Arcadia.ApiClient;

public sealed record GetCollage200Response
{
    [JsonPropertyName("data")]
    public required CollageEnriched Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
