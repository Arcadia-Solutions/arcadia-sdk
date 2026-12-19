namespace Arcadia.ApiClient;

/// <summary>Column a user sorts the threads of a forum sub-category by</summary>
[JsonConverter(typeof(JsonStringEnumConverter<ForumSubCategoryThreadsOrderByColumn>))]
public enum ForumSubCategoryThreadsOrderByColumn
{
    [JsonStringEnumMemberName("name")]
    Name,
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("latest_post")]
    LatestPost,
    [JsonStringEnumMemberName("posts_amount")]
    PostsAmount,
    [JsonStringEnumMemberName("views_count")]
    ViewsCount,
}
