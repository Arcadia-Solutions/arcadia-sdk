namespace Arcadia.ApiClient;

/// <summary>The groups of endpoints an API key can be allowed to reach.</summary>
[JsonConverter(typeof(JsonStringEnumConverter<APIKeyScope>))]
public enum APIKeyScope
{
    [JsonStringEnumMemberName("user")]
    User,
    [JsonStringEnumMemberName("torrents")]
    Torrents,
    [JsonStringEnumMemberName("requests")]
    Requests,
    [JsonStringEnumMemberName("forum")]
    Forum,
    [JsonStringEnumMemberName("wiki")]
    Wiki,
}
