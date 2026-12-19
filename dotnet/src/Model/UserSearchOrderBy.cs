namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<UserSearchOrderBy>))]
public enum UserSearchOrderBy
{
    [JsonStringEnumMemberName("username")]
    Username,
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("uploaded")]
    Uploaded,
    [JsonStringEnumMemberName("downloaded")]
    Downloaded,
    [JsonStringEnumMemberName("torrents")]
    Torrents,
    [JsonStringEnumMemberName("title_groups")]
    TitleGroups,
    [JsonStringEnumMemberName("title_group_comments")]
    TitleGroupComments,
    [JsonStringEnumMemberName("forum_posts")]
    ForumPosts,
    [JsonStringEnumMemberName("forum_threads")]
    ForumThreads,
    [JsonStringEnumMemberName("bonus_points")]
    BonusPoints,
    [JsonStringEnumMemberName("seeding")]
    Seeding,
    [JsonStringEnumMemberName("last_seen")]
    LastSeen,
    [JsonStringEnumMemberName("title_group_tags_applied")]
    TitleGroupTagsApplied,
    [JsonStringEnumMemberName("class")]
    Class,
}
