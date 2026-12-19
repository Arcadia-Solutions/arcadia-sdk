namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<SiteHighlightItemType>))]
public enum SiteHighlightItemType
{
    [JsonStringEnumMemberName("title_group")]
    TitleGroup,
    [JsonStringEnumMemberName("series")]
    Series,
    [JsonStringEnumMemberName("artist")]
    Artist,
}
