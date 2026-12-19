namespace Arcadia.ApiClient;

public sealed record SearchTorrentRequests200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTorrentRequestWithTitleGroupLite Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
