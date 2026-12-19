namespace Arcadia.ApiClient;

public sealed record EmojiUsage
{
    [JsonPropertyName("emoji_id")]
    public required int EmojiId { get; init; }

    [JsonPropertyName("reactions_amount")]
    public required long ReactionsAmount { get; init; }
}
