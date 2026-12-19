namespace Arcadia.ApiClient;

public sealed record UserCreatedConversationMessage
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("conversation_id")]
    public required long ConversationId { get; init; }
}
