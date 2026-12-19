namespace Arcadia.ApiClient;

public sealed record GetSeries200Response
{
    [JsonPropertyName("data")]
    public required SeriesEnriched Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
