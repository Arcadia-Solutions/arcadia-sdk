namespace Arcadia.ApiClient;

/// <summary>One emoji used on one piece of content, with its count.</summary>
public sealed record ContentReaction
{
    [JsonPropertyName("amount")]
    public required long Amount { get; init; }

    [JsonPropertyName("emoji_id")]
    public required int EmojiId { get; init; }

    [JsonPropertyName("emoji_image_version")]
    public required long EmojiImageVersion { get; init; }

    [JsonPropertyName("emoji_name")]
    public required string EmojiName { get; init; }

    [JsonPropertyName("reacted_by_current_user")]
    public required bool ReactedByCurrentUser { get; init; }

    [JsonPropertyName("emoji_unicode_character")]
    public string? EmojiUnicodeCharacter { get; init; }
}
