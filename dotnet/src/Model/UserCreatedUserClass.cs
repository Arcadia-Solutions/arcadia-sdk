namespace Arcadia.ApiClient;

public sealed record UserCreatedUserClass
{
    [JsonPropertyName("automatic_demotion")]
    public required bool AutomaticDemotion { get; init; }

    [JsonPropertyName("automatic_promotion")]
    public required bool AutomaticPromotion { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("new_permissions")]
    public required List<UserPermission> NewPermissions { get; init; }

    [JsonPropertyName("promotion_allowed_while_warned")]
    public required bool PromotionAllowedWhileWarned { get; init; }

    [JsonPropertyName("promotion_cost_bonus_points")]
    public required long PromotionCostBonusPoints { get; init; }

    [JsonPropertyName("required_account_age_in_days")]
    public required int RequiredAccountAgeInDays { get; init; }

    [JsonPropertyName("required_average_seeding_time_in_hours")]
    public required int RequiredAverageSeedingTimeInHours { get; init; }

    [JsonPropertyName("required_downloaded")]
    public required long RequiredDownloaded { get; init; }

    [JsonPropertyName("required_forum_posts")]
    public required int RequiredForumPosts { get; init; }

    [JsonPropertyName("required_forum_posts_in_unique_threads")]
    public required int RequiredForumPostsInUniqueThreads { get; init; }

    [JsonPropertyName("required_ratio")]
    public required double RequiredRatio { get; init; }

    [JsonPropertyName("required_seeding_size")]
    public required long RequiredSeedingSize { get; init; }

    [JsonPropertyName("required_title_group_comments")]
    public required int RequiredTitleGroupComments { get; init; }

    [JsonPropertyName("required_torrent_snatched")]
    public required int RequiredTorrentSnatched { get; init; }

    [JsonPropertyName("required_torrent_uploads")]
    public required int RequiredTorrentUploads { get; init; }

    [JsonPropertyName("required_torrent_uploads_in_unique_title_groups")]
    public required int RequiredTorrentUploadsInUniqueTitleGroups { get; init; }

    [JsonPropertyName("required_uploaded")]
    public required long RequiredUploaded { get; init; }

    [JsonPropertyName("max_snatches_per_day")]
    public int? MaxSnatchesPerDay { get; init; }

    [JsonPropertyName("previous_user_class")]
    public string? PreviousUserClass { get; init; }
}
