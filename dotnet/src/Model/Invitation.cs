namespace Arcadia.ApiClient;

public sealed record Invitation
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("expires_at")]
    public required DateTimeOffset ExpiresAt { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("invitation_key")]
    public required string InvitationKey { get; init; }

    [JsonPropertyName("message")]
    public required string Message { get; init; }

    [JsonPropertyName("receiver_email")]
    public required string ReceiverEmail { get; init; }

    [JsonPropertyName("sender_id")]
    public required int SenderId { get; init; }

    [JsonPropertyName("inviter_notes")]
    public string? InviterNotes { get; init; }

    [JsonPropertyName("receiver_id")]
    public int? ReceiverId { get; init; }

    [JsonPropertyName("user_application_id")]
    public long? UserApplicationId { get; init; }
}
