namespace Arcadia.ApiClient;

public sealed record RehashTorrentsResponse
{
    [JsonPropertyName("updated_torrents_amount")]
    public required long UpdatedTorrentsAmount { get; init; }
}
