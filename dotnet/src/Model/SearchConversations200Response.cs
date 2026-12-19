namespace Arcadia.ApiClient;

public sealed record SearchConversations200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsConversationSearchResult Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
