namespace Arcadia.ApiClient;

public sealed record GetUserApplications200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsUserApplicationHierarchy Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
