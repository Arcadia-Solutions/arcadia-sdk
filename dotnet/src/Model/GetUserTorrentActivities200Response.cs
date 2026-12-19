namespace Arcadia.ApiClient;

public sealed record GetUserTorrentActivities200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTorrentActivityAndTitleGroup Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
