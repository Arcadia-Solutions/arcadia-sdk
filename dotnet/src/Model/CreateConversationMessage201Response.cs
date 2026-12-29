namespace Arcadia.ApiClient;

public sealed record CreateConversationMessage201Response
{
    [JsonPropertyName("data")]
    public required ConversationMessage Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
