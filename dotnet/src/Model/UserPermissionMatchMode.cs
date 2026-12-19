namespace Arcadia.ApiClient;

/// <summary>How the users of a search are matched against the searched permissions.</summary>
[JsonConverter(typeof(JsonStringEnumConverter<UserPermissionMatchMode>))]
public enum UserPermissionMatchMode
{
    [JsonStringEnumMemberName("any")]
    Any,
    [JsonStringEnumMemberName("all")]
    All,
}
