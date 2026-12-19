namespace Arcadia.ApiClient;

/// <summary>User information displayed as a list, that a user can hide with their paranoia settings. Each variant matches the [`DisplayableUserStats`] variant counting the same information: a list is hidden as soon as its count is hidden.</summary>
[JsonConverter(typeof(JsonStringEnumConverter<HideableUserList>))]
public enum HideableUserList
{
    [JsonStringEnumMemberName("torrents")]
    Torrents,
    [JsonStringEnumMemberName("snatched")]
    Snatched,
    [JsonStringEnumMemberName("forum_posts")]
    ForumPosts,
    [JsonStringEnumMemberName("title_group_comments")]
    TitleGroupComments,
    [JsonStringEnumMemberName("request_comments")]
    RequestComments,
    [JsonStringEnumMemberName("title_group_ratings")]
    TitleGroupRatings,
}
