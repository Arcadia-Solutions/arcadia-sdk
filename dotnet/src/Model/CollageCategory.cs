namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<CollageCategory>))]
public enum CollageCategory
{
    [JsonStringEnumMemberName("Personal")]
    Personal,
    [JsonStringEnumMemberName("Staff Picks")]
    StaffPicks,
    [JsonStringEnumMemberName("External")]
    External,
    [JsonStringEnumMemberName("Theme")]
    Theme,
}
