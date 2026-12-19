namespace Arcadia.ApiClient;

/// <summary>The value threads within a forum sub-category are sorted by. Defaults to `LatestPost` and is changeable by users with the edit forum sub-category permission.</summary>
[JsonConverter(typeof(JsonStringEnumConverter<ForumThreadSortBy>))]
public enum ForumThreadSortBy
{
    [JsonStringEnumMemberName("latest_post")]
    LatestPost,
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("name")]
    Name,
    [JsonStringEnumMemberName("posts_amount")]
    PostsAmount,
    [JsonStringEnumMemberName("views_count")]
    ViewsCount,
}
