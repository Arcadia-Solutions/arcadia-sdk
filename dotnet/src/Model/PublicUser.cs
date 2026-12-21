namespace Arcadia.ApiClient;

/// <summary>A user's profile as seen by another user. Every statistic that the user can hide with their paranoia settings is optional, and is set to `None` when the requesting user is not allowed to see it.</summary>
public sealed record PublicUser
{
    [JsonPropertyName("banned")]
    public required bool Banned { get; init; }

    [JsonPropertyName("class_locked")]
    public required bool ClassLocked { get; init; }

    [JsonPropertyName("class_name")]
    public required string ClassName { get; init; }

    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("paranoia_hidden_lists")]
    public required List<HideableUserList> ParanoiaHiddenLists { get; init; }

    [JsonPropertyName("paranoia_hidden_stats")]
    public required List<DisplayableUserStats> ParanoiaHiddenStats { get; init; }

    [JsonPropertyName("username")]
    public required string Username { get; init; }

    [JsonPropertyName("warned")]
    public required bool Warned { get; init; }

    [JsonPropertyName("artist_comments")]
    public long? ArtistComments { get; init; }

    [JsonPropertyName("avatar")]
    public string? Avatar { get; init; }

    [JsonPropertyName("average_seeding_time")]
    public long? AverageSeedingTime { get; init; }

    [JsonPropertyName("bonus_points")]
    public long? BonusPoints { get; init; }

    [JsonPropertyName("collages_started")]
    public long? CollagesStarted { get; init; }

    [JsonPropertyName("created_at")]
    public DateTimeOffset? CreatedAt { get; init; }

    [JsonPropertyName("custom_title")]
    public string? CustomTitle { get; init; }

    [JsonPropertyName("downloaded")]
    public long? Downloaded { get; init; }

    [JsonPropertyName("edition_groups")]
    public int? EditionGroups { get; init; }

    /// <summary>only sent to the user themselves and to staff that can edit them</summary>
    [JsonPropertyName("email")]
    public string? Email { get; init; }

    [JsonPropertyName("forum_posts")]
    public int? ForumPosts { get; init; }

    [JsonPropertyName("forum_threads")]
    public int? ForumThreads { get; init; }

    [JsonPropertyName("invitations")]
    public int? Invitations { get; init; }

    [JsonPropertyName("invited")]
    public long? Invited { get; init; }

    [JsonPropertyName("last_seen")]
    public DateTimeOffset? LastSeen { get; init; }

    [JsonPropertyName("leeching")]
    public int? Leeching { get; init; }

    [JsonPropertyName("real_downloaded")]
    public long? RealDownloaded { get; init; }

    [JsonPropertyName("real_uploaded")]
    public long? RealUploaded { get; init; }

    [JsonPropertyName("request_comments")]
    public int? RequestComments { get; init; }

    [JsonPropertyName("requests_filled")]
    public long? RequestsFilled { get; init; }

    [JsonPropertyName("requests_voted")]
    public long? RequestsVoted { get; init; }

    [JsonPropertyName("seeding")]
    public int? Seeding { get; init; }

    [JsonPropertyName("seeding_size")]
    public long? SeedingSize { get; init; }

    [JsonPropertyName("snatched")]
    public int? Snatched { get; init; }

    [JsonPropertyName("title_group_comments")]
    public int? TitleGroupComments { get; init; }

    [JsonPropertyName("title_group_ratings")]
    public int? TitleGroupRatings { get; init; }

    [JsonPropertyName("title_groups")]
    public int? TitleGroups { get; init; }

    [JsonPropertyName("torrents")]
    public int? Torrents { get; init; }

    [JsonPropertyName("uploaded")]
    public long? Uploaded { get; init; }
}
