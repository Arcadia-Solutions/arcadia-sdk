namespace Arcadia.ApiClient;

public sealed record TorrentTitleGroupId
{
    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }
}
