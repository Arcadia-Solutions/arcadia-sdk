namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<StatsInterval>))]
public enum StatsInterval
{
    [JsonStringEnumMemberName("hour")]
    Hour,
    [JsonStringEnumMemberName("day")]
    Day,
    [JsonStringEnumMemberName("week")]
    Week,
    [JsonStringEnumMemberName("month")]
    Month,
    [JsonStringEnumMemberName("year")]
    Year,
}
