namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<LogChecksum>))]
public enum LogChecksum
{
    [JsonStringEnumMemberName("valid")]
    Valid,
    [JsonStringEnumMemberName("invalid")]
    Invalid,
    [JsonStringEnumMemberName("missing")]
    Missing,
}
