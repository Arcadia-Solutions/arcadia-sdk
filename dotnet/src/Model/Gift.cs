namespace Arcadia.ApiClient;

public sealed record Gift
{
    [JsonPropertyName("bonus_points")]
    public required long BonusPoints { get; init; }

    [JsonPropertyName("freeleech_tokens")]
    public required int FreeleechTokens { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("message")]
    public required string Message { get; init; }

    [JsonPropertyName("receiver_id")]
    public required int ReceiverId { get; init; }

    [JsonPropertyName("sender_id")]
    public required int SenderId { get; init; }

    [JsonPropertyName("sent_at")]
    public required DateTimeOffset SentAt { get; init; }
}
