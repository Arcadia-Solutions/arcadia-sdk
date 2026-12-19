namespace Arcadia.ApiClient;

public sealed record SentInvitation
{
    [JsonPropertyName("message")]
    public required string Message { get; init; }

    [JsonPropertyName("receiver_email")]
    public required string ReceiverEmail { get; init; }

    [JsonPropertyName("inviter_notes")]
    public string? InviterNotes { get; init; }

    [JsonPropertyName("user_application_id")]
    public long? UserApplicationId { get; init; }
}
