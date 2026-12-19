namespace Arcadia.ApiClient;

public sealed record SearchUserTitleGroupComments200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTitleGroupCommentWithLocation Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
