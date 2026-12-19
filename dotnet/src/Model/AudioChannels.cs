namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<AudioChannels>))]
public enum AudioChannels
{
    [JsonStringEnumMemberName("1.0")]
    _10,
    [JsonStringEnumMemberName("2.0")]
    _20,
    [JsonStringEnumMemberName("2.1")]
    _21,
    [JsonStringEnumMemberName("5.0")]
    _50,
    [JsonStringEnumMemberName("5.1")]
    _51,
    [JsonStringEnumMemberName("7.1")]
    _71,
}
