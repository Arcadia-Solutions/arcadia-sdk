namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<UserBadgeType>))]
public enum UserBadgeType
{
    [JsonStringEnumMemberName("manual")]
    Manual,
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
