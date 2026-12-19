namespace Arcadia.ApiClient;

public sealed record SearchUserTorrentRequestComments200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTorrentRequestCommentWithLocation Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
