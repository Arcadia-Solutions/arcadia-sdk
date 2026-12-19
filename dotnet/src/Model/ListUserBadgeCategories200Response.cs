namespace Arcadia.ApiClient;

public sealed record ListUserBadgeCategories200Response
{
    [JsonPropertyName("data")]
    public required List<UserBadgeCategory> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
