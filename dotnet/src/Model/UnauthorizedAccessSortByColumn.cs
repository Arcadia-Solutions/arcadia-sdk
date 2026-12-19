namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<UnauthorizedAccessSortByColumn>))]
public enum UnauthorizedAccessSortByColumn
{
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("missing_permission")]
    MissingPermission,
    [JsonStringEnumMemberName("username")]
    Username,
    [JsonStringEnumMemberName("path")]
    Path,
}
