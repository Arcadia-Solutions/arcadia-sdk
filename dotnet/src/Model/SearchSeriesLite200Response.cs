namespace Arcadia.ApiClient;

public sealed record SearchSeriesLite200Response
{
    [JsonPropertyName("data")]
    public required List<SeriesLite> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
