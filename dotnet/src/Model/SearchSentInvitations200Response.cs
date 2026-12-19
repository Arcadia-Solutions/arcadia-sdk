namespace Arcadia.ApiClient;

public sealed record SearchSentInvitations200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsInvitationHierarchy Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
