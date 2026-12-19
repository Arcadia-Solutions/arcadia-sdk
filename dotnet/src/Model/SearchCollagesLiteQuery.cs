namespace Arcadia.ApiClient;

public sealed record SearchCollagesLiteQuery
{
    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("results_amount")]
    public required int ResultsAmount { get; init; }
}
