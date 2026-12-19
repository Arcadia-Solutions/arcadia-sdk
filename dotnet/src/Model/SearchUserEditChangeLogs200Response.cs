namespace Arcadia.ApiClient;

public sealed record SearchUserEditChangeLogs200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsUserEditChangeLogResult Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
