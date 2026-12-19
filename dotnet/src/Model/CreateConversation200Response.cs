namespace Arcadia.ApiClient;

public sealed record CreateConversation200Response
{
    [JsonPropertyName("data")]
    public required Conversation Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
