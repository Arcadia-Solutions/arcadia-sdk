namespace Arcadia.ApiClient;

public sealed record UpdatedUserPermissions
{
    [JsonPropertyName("permissions")]
    public required List<UserPermission> Permissions { get; init; }
}
