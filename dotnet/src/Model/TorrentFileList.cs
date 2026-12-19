namespace Arcadia.ApiClient;

public sealed record TorrentFileList
{
    [JsonPropertyName("files")]
    public required List<TorrentFileEntry> Files { get; init; }

    [JsonPropertyName("parent_folder")]
    public required string ParentFolder { get; init; }
}
