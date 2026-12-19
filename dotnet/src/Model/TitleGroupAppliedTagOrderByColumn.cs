namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<TitleGroupAppliedTagOrderByColumn>))]
public enum TitleGroupAppliedTagOrderByColumn
{
    [JsonStringEnumMemberName("tag_name")]
    TagName,
    [JsonStringEnumMemberName("username")]
    Username,
    [JsonStringEnumMemberName("title_group_name")]
    TitleGroupName,
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("title_group_tags_amount")]
    TitleGroupTagsAmount,
    [JsonStringEnumMemberName("content_type")]
    ContentType,
    [JsonStringEnumMemberName("user_applied_tags_amount")]
    UserAppliedTagsAmount,
}
