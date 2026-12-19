namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<SeriesSearchOrderByColumn>))]
public enum SeriesSearchOrderByColumn
{
    [JsonStringEnumMemberName("name")]
    Name,
    [JsonStringEnumMemberName("title_groups_amount")]
    TitleGroupsAmount,
}
