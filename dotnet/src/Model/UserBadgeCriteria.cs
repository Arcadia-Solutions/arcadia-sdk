namespace Arcadia.ApiClient;

public sealed record UserBadgeCriteria
{
    [JsonPropertyName("type")]
    public required UserBadgeCriteriaType Type { get; init; }

    [JsonPropertyName("minimum_title_group_amount")]
    public long? MinimumTitleGroupAmount { get; init; }

    [JsonPropertyName("search")]
    public TorrentSearch? Search { get; init; }

    [JsonPropertyName("minimum_post_amount")]
    public int? MinimumPostAmount { get; init; }

    [JsonPropertyName("minimum_post_character_count")]
    public int? MinimumPostCharacterCount { get; init; }

    [JsonPropertyName("required_substring")]
    public string? RequiredSubstring { get; init; }

    [JsonPropertyName("minimum_thread_amount")]
    public int? MinimumThreadAmount { get; init; }

    [JsonPropertyName("minimum_thread_name_character_count")]
    public int? MinimumThreadNameCharacterCount { get; init; }

    [JsonPropertyName("calendar_id")]
    public int? CalendarId { get; init; }

    /// <summary>only the doors with these names are counted, every door is counted when empty</summary>
    [JsonPropertyName("door_names")]
    public List<string>? DoorNames { get; init; }

    [JsonPropertyName("minimum_opened_door_amount")]
    public int? MinimumOpenedDoorAmount { get; init; }

    [JsonPropertyName("minimum_account_age_in_days")]
    public int? MinimumAccountAgeInDays { get; init; }

    [JsonPropertyName("maximum_rating")]
    public int? MaximumRating { get; init; }

    [JsonPropertyName("minimum_rating")]
    public int? MinimumRating { get; init; }

    [JsonPropertyName("minimum_rating_amount")]
    public long? MinimumRatingAmount { get; init; }
}

[JsonConverter(typeof(JsonStringEnumConverter<UserBadgeCriteriaType>))]
public enum UserBadgeCriteriaType
{
    [JsonStringEnumMemberName("torrents_uploaded")]
    TorrentsUploaded,
    [JsonStringEnumMemberName("forum_posts")]
    ForumPosts,
    [JsonStringEnumMemberName("forum_threads")]
    ForumThreads,
    [JsonStringEnumMemberName("advent_calendar_doors")]
    AdventCalendarDoors,
    [JsonStringEnumMemberName("account_age")]
    AccountAge,
    [JsonStringEnumMemberName("title_group_ratings")]
    TitleGroupRatings,
}
