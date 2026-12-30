namespace Arcadia.ApiClient;

/// <summary>The periods end now, `last_day` is the last 24 hours</summary>
[JsonConverter(typeof(JsonStringEnumConverter<TopPeriod>))]
public enum TopPeriod
{
    [JsonStringEnumMemberName("last_day")]
    LastDay,
    [JsonStringEnumMemberName("last_week")]
    LastWeek,
    [JsonStringEnumMemberName("last_month")]
    LastMonth,
    [JsonStringEnumMemberName("last_year")]
    LastYear,
    [JsonStringEnumMemberName("all_time")]
    AllTime,
}
