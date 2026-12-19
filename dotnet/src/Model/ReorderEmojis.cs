namespace Arcadia.ApiClient;

public sealed record ReorderEmojis
{
    [JsonPropertyName("emojis")]
    public required List<ReorderEmojiEntry> Emojis { get; init; }
}
