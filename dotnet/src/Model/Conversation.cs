namespace Arcadia.ApiClient;

public sealed record Conversation
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("locked")]
    public required bool Locked { get; init; }

    [JsonPropertyName("receiver_id")]
    public required int ReceiverId { get; init; }

    [JsonPropertyName("receiver_last_seen_at")]
    public required DateTimeOffset ReceiverLastSeenAt { get; init; }

    [JsonPropertyName("sender_id")]
    public required int SenderId { get; init; }

    [JsonPropertyName("sender_last_seen_at")]
    public required DateTimeOffset SenderLastSeenAt { get; init; }

    [JsonPropertyName("subject")]
    public required string Subject { get; init; }
}
