namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<AdventCalendarLateOpeningPolicy>))]
public enum AdventCalendarLateOpeningPolicy
{
    [JsonStringEnumMemberName("during_door_window")]
    DuringDoorWindow,
    [JsonStringEnumMemberName("grace_period")]
    GracePeriod,
    [JsonStringEnumMemberName("until_event_end")]
    UntilEventEnd,
}
