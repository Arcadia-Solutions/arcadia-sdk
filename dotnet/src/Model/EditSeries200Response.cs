namespace Arcadia.ApiClient;

public sealed record EditSeries200Response
{
    [JsonPropertyName("data")]
    public required Series Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
