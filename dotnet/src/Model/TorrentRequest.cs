namespace Arcadia.ApiClient;

public sealed record TorrentRequest
{
    [JsonPropertyName("container")]
    public required List<string> Container { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("features")]
    public required List<Features> Features { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("media")]
    public required TorrentRequestMedia Media { get; init; }

    [JsonPropertyName("source")]
    public required List<Source> Source { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    /// <summary>only set for books</summary>
    [JsonPropertyName("book_format")]
    public BookFormat? BookFormat { get; init; }

    [JsonPropertyName("description")]
    public string? Description { get; init; }

    [JsonPropertyName("edition_name")]
    public string? EditionName { get; init; }

    [JsonPropertyName("filled_at")]
    public DateTimeOffset? FilledAt { get; init; }

    [JsonPropertyName("filled_by_torrent_id")]
    public int? FilledByTorrentId { get; init; }

    [JsonPropertyName("filled_by_user_id")]
    public int? FilledByUserId { get; init; }

    [JsonPropertyName("release_group")]
    public string? ReleaseGroup { get; init; }
}
