namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<ContentType>))]
public enum ContentType
{
    [JsonStringEnumMemberName("movie")]
    Movie,
    [JsonStringEnumMemberName("video")]
    Video,
    [JsonStringEnumMemberName("tv_show")]
    TvShow,
    [JsonStringEnumMemberName("music")]
    Music,
    [JsonStringEnumMemberName("podcast")]
    Podcast,
    [JsonStringEnumMemberName("software")]
    Software,
    [JsonStringEnumMemberName("book")]
    Book,
    [JsonStringEnumMemberName("live_performance")]
    LivePerformance,
    [JsonStringEnumMemberName("collection")]
    Collection,
}
