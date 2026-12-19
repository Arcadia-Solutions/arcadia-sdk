namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<ForumStatsMetric>))]
public enum ForumStatsMetric
{
    [JsonStringEnumMemberName("threads")]
    Threads,
    [JsonStringEnumMemberName("posts")]
    Posts,
}
