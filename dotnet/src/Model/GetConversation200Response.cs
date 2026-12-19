namespace Arcadia.ApiClient;

public sealed record GetConversation200Response
{
    [JsonPropertyName("data")]
    public required ConversationHierarchy Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
