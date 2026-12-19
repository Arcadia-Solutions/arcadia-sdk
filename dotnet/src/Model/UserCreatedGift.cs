namespace Arcadia.ApiClient;

public sealed record UserCreatedGift
{
    [JsonPropertyName("bonus_points")]
    public required long BonusPoints { get; init; }

    [JsonPropertyName("freeleech_tokens")]
    public required int FreeleechTokens { get; init; }

    [JsonPropertyName("message")]
    public required string Message { get; init; }

    [JsonPropertyName("receiver_id")]
    public required int ReceiverId { get; init; }
}
