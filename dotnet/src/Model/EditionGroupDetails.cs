namespace Arcadia.ApiClient;

/// <summary>The attributes of an edition group that depend on the content type of its title group</summary>
public sealed record EditionGroupDetails
{
    [JsonPropertyName("content_type")]
    public required EditionGroupDetailsContentType ContentType { get; init; }

    [JsonPropertyName("catalogue_number")]
    public string? CatalogueNumber { get; init; }

    [JsonPropertyName("record_label")]
    public string? RecordLabel { get; init; }

    [JsonPropertyName("book_format")]
    public BookFormat? BookFormat { get; init; }

    [JsonPropertyName("isbn_13")]
    public string? Isbn13 { get; init; }

    [JsonPropertyName("location")]
    public string? Location { get; init; }
}

[JsonConverter(typeof(JsonStringEnumConverter<EditionGroupDetailsContentType>))]
public enum EditionGroupDetailsContentType
{
    [JsonStringEnumMemberName("movie")]
    Movie,
    [JsonStringEnumMemberName("video")]
    Video,
    [JsonStringEnumMemberName("tv_show")]
    TvShow,
    [JsonStringEnumMemberName("music")]
    Music,
    [JsonStringEnumMemberName("podcast")]
    Podcast,
    [JsonStringEnumMemberName("software")]
    Software,
    [JsonStringEnumMemberName("book")]
    Book,
    [JsonStringEnumMemberName("live_performance")]
    LivePerformance,
    [JsonStringEnumMemberName("collection")]
    Collection,
}
