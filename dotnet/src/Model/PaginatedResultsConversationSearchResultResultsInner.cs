namespace Arcadia.ApiClient;

public sealed record PaginatedResultsConversationSearchResultResultsInner
{
    [JsonPropertyName("conversation_created_at")]
    public required DateTimeOffset ConversationCreatedAt { get; init; }

    [JsonPropertyName("conversation_id")]
    public required long ConversationId { get; init; }

    [JsonPropertyName("correspondent_banned")]
    public required bool CorrespondentBanned { get; init; }

    [JsonPropertyName("correspondent_id")]
    public required int CorrespondentId { get; init; }

    [JsonPropertyName("correspondent_username")]
    public required string CorrespondentUsername { get; init; }

    [JsonPropertyName("correspondent_warned")]
    public required bool CorrespondentWarned { get; init; }

    [JsonPropertyName("last_message_created_at")]
    public required DateTimeOffset LastMessageCreatedAt { get; init; }

    [JsonPropertyName("last_message_created_by_id")]
    public required int LastMessageCreatedById { get; init; }

    [JsonPropertyName("last_message_created_by_username")]
    public required string LastMessageCreatedByUsername { get; init; }

    [JsonPropertyName("locked")]
    public required bool Locked { get; init; }

    [JsonPropertyName("messages_amount")]
    public required long MessagesAmount { get; init; }

    [JsonPropertyName("receiver_banned")]
    public required bool ReceiverBanned { get; init; }

    [JsonPropertyName("receiver_id")]
    public required int ReceiverId { get; init; }

    [JsonPropertyName("receiver_username")]
    public required string ReceiverUsername { get; init; }

    [JsonPropertyName("receiver_warned")]
    public required bool ReceiverWarned { get; init; }

    [JsonPropertyName("sender_banned")]
    public required bool SenderBanned { get; init; }

    [JsonPropertyName("sender_id")]
    public required int SenderId { get; init; }

    [JsonPropertyName("sender_last_seen_at")]
    public required DateTimeOffset SenderLastSeenAt { get; init; }

    [JsonPropertyName("sender_username")]
    public required string SenderUsername { get; init; }

    [JsonPropertyName("sender_warned")]
    public required bool SenderWarned { get; init; }

    [JsonPropertyName("subject")]
    public required string Subject { get; init; }

    [JsonPropertyName("receiver_last_seen_at")]
    public DateTimeOffset? ReceiverLastSeenAt { get; init; }
}
