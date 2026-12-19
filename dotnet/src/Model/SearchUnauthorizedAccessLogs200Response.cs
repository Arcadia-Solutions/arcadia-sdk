namespace Arcadia.ApiClient;

public sealed record SearchUnauthorizedAccessLogs200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsUnauthorizedAccess Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
