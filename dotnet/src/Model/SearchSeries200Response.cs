namespace Arcadia.ApiClient;

public sealed record SearchSeries200Response
{
    [JsonPropertyName("data")]
    public required SeriesSearchResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
