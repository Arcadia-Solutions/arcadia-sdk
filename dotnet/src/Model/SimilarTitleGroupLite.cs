namespace Arcadia.ApiClient;

public sealed record SimilarTitleGroupLite
{
    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("cover")]
    public string? Cover { get; init; }

    [JsonPropertyName("note")]
    public string? Note { get; init; }

    [JsonPropertyName("original_release_date")]
    public required DateOnly? OriginalReleaseDate { get; init; }
}
