namespace Arcadia.ApiClient;

public sealed record DeleteConversationsForm
{
    [JsonPropertyName("conversation_ids")]
    public required List<long> ConversationIds { get; init; }
}
