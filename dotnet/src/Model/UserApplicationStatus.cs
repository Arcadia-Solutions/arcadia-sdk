namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<UserApplicationStatus>))]
public enum UserApplicationStatus
{
    [JsonStringEnumMemberName("pending")]
    Pending,
    [JsonStringEnumMemberName("accepted")]
    Accepted,
    [JsonStringEnumMemberName("rejected")]
    Rejected,
}
