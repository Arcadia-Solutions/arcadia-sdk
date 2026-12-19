namespace Arcadia.ApiClient;

public sealed record CreateConversationMessage200Response
{
    [JsonPropertyName("data")]
    public required ConversationMessage Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
