namespace Arcadia.ApiClient;

public sealed record GetUserPermissions200Response
{
    [JsonPropertyName("data")]
    public required List<UserPermission> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
