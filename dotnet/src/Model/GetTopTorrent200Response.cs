namespace Arcadia.ApiClient;

public sealed record GetTopTorrent200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTorrentHierarchyLite Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
