namespace Arcadia.ApiClient;

public sealed record BonusPointsEndpoint
{
    [JsonPropertyName("amount")]
    public required long Amount { get; init; }

    [JsonPropertyName("method")]
    public required HttpMethod Method { get; init; }

    [JsonPropertyName("path_prefix")]
    public required string PathPrefix { get; init; }

    [JsonPropertyName("probability")]
    public required int Probability { get; init; }
}
