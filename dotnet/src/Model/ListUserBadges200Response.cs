namespace Arcadia.ApiClient;

public sealed record ListUserBadges200Response
{
    [JsonPropertyName("data")]
    public required List<UserBadgeListItem> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
