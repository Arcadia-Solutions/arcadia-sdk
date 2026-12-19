namespace Arcadia.ApiClient;

public sealed record GetMe200Response
{
    [JsonPropertyName("data")]
    public required Profile Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
