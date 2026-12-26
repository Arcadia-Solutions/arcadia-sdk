namespace Arcadia.ApiClient;

public sealed record MassGiftResult
{
    [JsonPropertyName("gifts_sent")]
    public required long GiftsSent { get; init; }
}
