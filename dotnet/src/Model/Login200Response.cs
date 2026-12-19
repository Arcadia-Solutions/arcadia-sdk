namespace Arcadia.ApiClient;

public sealed record Login200Response
{
    [JsonPropertyName("data")]
    public required LoginResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
