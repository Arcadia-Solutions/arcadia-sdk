namespace Arcadia.ApiClient;

public sealed record GetTorrentActivitiesOverview200Response
{
    [JsonPropertyName("data")]
    public required TorrentActivitiesOverview Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
