namespace Arcadia.ApiClient;

public sealed record ConversationHierarchy
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("locked")]
    public required bool Locked { get; init; }

    [JsonPropertyName("messages")]
    public required List<ConversationMessageHierarchy> Messages { get; init; }

    [JsonPropertyName("receiver")]
    public required UserLiteAvatar Receiver { get; init; }

    [JsonPropertyName("receiver_last_seen_at")]
    public required DateTimeOffset ReceiverLastSeenAt { get; init; }

    [JsonPropertyName("sender")]
    public required UserLiteAvatar Sender { get; init; }

    [JsonPropertyName("sender_last_seen_at")]
    public required DateTimeOffset SenderLastSeenAt { get; init; }

    [JsonPropertyName("subject")]
    public required string Subject { get; init; }

    [JsonPropertyName("receiver_deleted_at")]
    public DateTimeOffset? ReceiverDeletedAt { get; init; }

    [JsonPropertyName("sender_deleted_at")]
    public DateTimeOffset? SenderDeletedAt { get; init; }
}
