namespace Arcadia.ApiClient;

public sealed record UserCreatedEditionGroup
{
    [JsonPropertyName("covers")]
    public required List<string> Covers { get; init; }

    [JsonPropertyName("external_links")]
    public required List<string> ExternalLinks { get; init; }

    [JsonPropertyName("release_date_only_year_known")]
    public required bool ReleaseDateOnlyYearKnown { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("book_format")]
    public BookFormat? BookFormat { get; init; }

    [JsonPropertyName("catalogue_number")]
    public string? CatalogueNumber { get; init; }

    [JsonPropertyName("isbn_13")]
    public string? Isbn13 { get; init; }

    [JsonPropertyName("location")]
    public string? Location { get; init; }

    [JsonPropertyName("record_label")]
    public string? RecordLabel { get; init; }

    [JsonPropertyName("description")]
    public string? Description { get; init; }

    [JsonPropertyName("distributor")]
    public string? Distributor { get; init; }

    [JsonPropertyName("name")]
    public string? Name { get; init; }

    [JsonPropertyName("release_date")]
    public required DateOnly? ReleaseDate { get; init; }

    [JsonPropertyName("source")]
    public Source? Source { get; init; }
}
