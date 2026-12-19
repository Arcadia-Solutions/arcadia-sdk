namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<AdventCalendarDoorState>))]
public enum AdventCalendarDoorState
{
    [JsonStringEnumMemberName("locked")]
    Locked,
    [JsonStringEnumMemberName("openable")]
    Openable,
    [JsonStringEnumMemberName("opened")]
    Opened,
    [JsonStringEnumMemberName("missed")]
    Missed,
}
