namespace Arcadia.ApiClient;

public sealed record SearchBonusPointsLogs200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsBonusPointsLog Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
