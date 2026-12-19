namespace Arcadia.ApiClient;

public sealed record UserCreatedForumPostReaction
{
    [JsonPropertyName("emoji_id")]
    public required int EmojiId { get; init; }

    [JsonPropertyName("forum_post_id")]
    public required long ForumPostId { get; init; }
}
