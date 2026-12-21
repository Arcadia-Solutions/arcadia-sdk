namespace Arcadia.ApiClient;

/// <summary>the invitation through which a user joined, as shown on their profile</summary>
public sealed record InviteInfo
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("expires_at")]
    public required DateTimeOffset ExpiresAt { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("message")]
    public required string Message { get; init; }

    [JsonPropertyName("receiver_email")]
    public required string ReceiverEmail { get; init; }

    [JsonPropertyName("sender")]
    public required UserLite Sender { get; init; }

    [JsonPropertyName("inviter_notes")]
    public string? InviterNotes { get; init; }

    [JsonPropertyName("user_application")]
    public UserApplication? UserApplication { get; init; }
}
