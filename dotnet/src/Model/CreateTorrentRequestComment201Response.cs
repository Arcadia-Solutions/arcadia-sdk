namespace Arcadia.ApiClient;

public sealed record CreateTorrentRequestComment201Response
{
    [JsonPropertyName("data")]
    public required TorrentRequestComment Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
