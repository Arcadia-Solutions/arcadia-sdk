namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<UserTorrentsArchiveKind>))]
public enum UserTorrentsArchiveKind
{
    [JsonStringEnumMemberName("uploaded")]
    Uploaded,
    [JsonStringEnumMemberName("snatched")]
    Snatched,
}
