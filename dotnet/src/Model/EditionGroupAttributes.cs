namespace Arcadia.ApiClient;

/// <summary>The columns of the attributes that only exist for some content types, as sent by the client</summary>
public sealed record EditionGroupAttributes
{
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
}
