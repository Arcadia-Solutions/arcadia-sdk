namespace Arcadia.ApiClient;

public sealed record GetForumSubCategoryAllowedPosters200Response
{
    [JsonPropertyName("data")]
    public required List<UserLiteAvatar> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
