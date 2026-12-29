namespace Arcadia.ApiClient;

public sealed record CreateConversation201Response
{
    [JsonPropertyName("data")]
    public required Conversation Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
