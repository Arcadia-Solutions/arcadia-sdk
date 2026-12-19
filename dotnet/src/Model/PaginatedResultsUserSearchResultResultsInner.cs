namespace Arcadia.ApiClient;

/// <summary>A user as seen in the user search. Like in [`PublicUser`], every statistic that the user can hide with their paranoia settings is set to `None` when the requesting user may not see it.</summary>
public sealed record PaginatedResultsUserSearchResultResultsInner
{
    [JsonPropertyName("banned")]
    public required bool Banned { get; init; }

    [JsonPropertyName("class_name")]
    public required string ClassName { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("paranoia_hidden_stats")]
    public required List<DisplayableUserStats> ParanoiaHiddenStats { get; init; }

    [JsonPropertyName("title_group_tags_applied")]
    public required long TitleGroupTagsApplied { get; init; }

    [JsonPropertyName("username")]
    public required string Username { get; init; }

    [JsonPropertyName("warned")]
    public required bool Warned { get; init; }

    [JsonPropertyName("avatar")]
    public string? Avatar { get; init; }

    [JsonPropertyName("bonus_points")]
    public long? BonusPoints { get; init; }

    [JsonPropertyName("created_at")]
    public DateTimeOffset? CreatedAt { get; init; }

    [JsonPropertyName("downloaded")]
    public long? Downloaded { get; init; }

    [JsonPropertyName("forum_posts")]
    public int? ForumPosts { get; init; }

    [JsonPropertyName("forum_threads")]
    public int? ForumThreads { get; init; }

    [JsonPropertyName("last_seen")]
    public DateTimeOffset? LastSeen { get; init; }

    [JsonPropertyName("seeding")]
    public int? Seeding { get; init; }

    [JsonPropertyName("title_group_comments")]
    public int? TitleGroupComments { get; init; }

    [JsonPropertyName("title_groups")]
    public int? TitleGroups { get; init; }

    [JsonPropertyName("torrents")]
    public int? Torrents { get; init; }

    [JsonPropertyName("uploaded")]
    public long? Uploaded { get; init; }
}
