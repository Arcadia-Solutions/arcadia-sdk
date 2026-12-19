namespace Arcadia.ApiClient;

public sealed record UserCreatedConversation
{
    [JsonPropertyName("first_message")]
    public required UserCreatedConversationMessage FirstMessage { get; init; }

    [JsonPropertyName("receiver_id")]
    public required int ReceiverId { get; init; }

    [JsonPropertyName("subject")]
    public required string Subject { get; init; }
}
