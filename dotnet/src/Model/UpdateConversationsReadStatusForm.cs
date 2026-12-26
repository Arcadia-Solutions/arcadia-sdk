namespace Arcadia.ApiClient;

public sealed record UpdateConversationsReadStatusForm
{
    [JsonPropertyName("conversation_ids")]
    public required List<long> ConversationIds { get; init; }

    [JsonPropertyName("read")]
    public required bool Read { get; init; }
}
