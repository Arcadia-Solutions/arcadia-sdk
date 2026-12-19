namespace Arcadia.ApiClient;

public sealed record SearchCollagesLite200Response
{
    [JsonPropertyName("data")]
    public required List<CollageLite> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
