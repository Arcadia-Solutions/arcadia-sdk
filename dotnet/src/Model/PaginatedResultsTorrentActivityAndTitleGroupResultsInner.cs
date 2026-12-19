namespace Arcadia.ApiClient;

public sealed record PaginatedResultsTorrentActivityAndTitleGroupResultsInner
{
    [JsonPropertyName("title_group")]
    public required TitleGroupHierarchyLite TitleGroup { get; init; }

    [JsonPropertyName("torrent_activity")]
    public required TorrentActivity TorrentActivity { get; init; }
}
