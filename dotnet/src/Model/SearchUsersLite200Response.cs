namespace Arcadia.ApiClient;

public sealed record SearchUsersLite200Response
{
    [JsonPropertyName("data")]
    public required List<UserLite> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
