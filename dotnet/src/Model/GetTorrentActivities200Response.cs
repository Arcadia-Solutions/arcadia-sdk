namespace Arcadia.ApiClient;

public sealed record GetTorrentActivities200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTorrentActivityAndUser Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
