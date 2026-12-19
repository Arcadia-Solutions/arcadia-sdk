namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<ForumStatsGroupBy>))]
public enum ForumStatsGroupBy
{
    [JsonStringEnumMemberName("none")]
    None,
    [JsonStringEnumMemberName("category")]
    Category,
    [JsonStringEnumMemberName("sub_category")]
    SubCategory,
    [JsonStringEnumMemberName("thread")]
    Thread,
    [JsonStringEnumMemberName("user")]
    User,
    [JsonStringEnumMemberName("user_class")]
    UserClass,
}
