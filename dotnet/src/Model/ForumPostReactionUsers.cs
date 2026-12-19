namespace Arcadia.ApiClient;

/// <summary>The users who used one emoji on one forum post.</summary>
public sealed record ForumPostReactionUsers
{
    [JsonPropertyName("emoji_id")]
    public required int EmojiId { get; init; }

    /// <summary>The real amount of reactions, which can be greater than `users.len()`.</summary>
    [JsonPropertyName("total_amount")]
    public required long TotalAmount { get; init; }

    /// <summary>Capped at 100 entries, oldest reaction first.</summary>
    [JsonPropertyName("users")]
    public required List<UserLite> Users { get; init; }
}
